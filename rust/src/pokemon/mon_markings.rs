//! Translated from `src/mon_markings.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::sound::PlaySE;
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `LoadSpriteSheets` with this module's view of its types.
#[inline]
fn LoadSpriteSheets(a0: crate::global::Loan<'_, SpriteSheet>) {
    crate::sprite::LoadSpriteSheets(a0.rom().cast());
}
/// `RequestDma3Copy` with this module's view of its types.
#[inline]
fn RequestDma3Copy(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
    a2: u16,
    a3: u8,
) -> i16 {
    crate::dma3_manager::RequestDma3Copy(a0.rom(), a1, a2, a3)
}
// The C's names for task and sprite data slots.
const sCursorYOffset: usize = 0;
const sMarkingId: usize = 0;
// Data tables (translate with cdata.py): sMonMarkings_Pal sMonMarkings_Gfx sOamData_MenuWindow sOamData_8x8 sAnim_Marking_CircleOff sAnim_Marking_CircleOn sAnim_Marking_SquareOff sAnim_Marking_SquareOn sAnim_Marking_TriangleOff sAnim_Marking_TriangleOn sAnim_Marking_HeartOff sAnim_Marking_HeartOn sAnim_Cursor sAnim_OKCancelText sAnims_MenuSprite sAnim_MenuWindow_UpperHalf sAnim_MenuWindow_LowerHalf sAnims_MenuWindow sOamData_MarkingCombo sAnim_MarkingCombo_AllOff sAnim_MarkingCombo_Circle sAnim_MarkingCombo_Square sAnim_MarkingCombo_CircleSquare sAnim_MarkingCombo_Triangle sAnim_MarkingCombo_CircleTriangle sAnim_MarkingCombo_SquareTriangle sAnim_MarkingCombo_CircleSquareTriangle sAnim_MarkingCombo_Heart sAnim_MarkingCombo_CircleHeart sAnim_MarkingCombo_SquareHeart sAnim_MarkingCombo_CircleSquareHeart sAnim_MarkingCombo_TriangleHeart sAnim_MarkingCombo_CircleTriangleHeart sAnim_MarkingCombo_SquareTriangleHeart sAnim_MarkingCombo_AllOn sAnims_MarkingCombo

const ANIM_CURSOR: u8 = 8;
const ANIM_TEXT: u8 = 9;
const SELECTION_CANCEL: i8 = 5;
const SELECTION_OK: i8 = 4;

static sAnims_MarkingCombo: Table<CArray<crate::global::Rom<AnimCmd>, 16>> =
    Table((&raw const crate::data::mon_markings::sAnims_MarkingCombo).cast());
static sAnims_MenuSprite: Table<CArray<crate::global::Rom<AnimCmd>, 10>> =
    Table((&raw const crate::data::mon_markings::sAnims_MenuSprite).cast());
static sAnims_MenuWindow: Table<CArray<crate::global::Rom<AnimCmd>, 2>> =
    Table((&raw const crate::data::mon_markings::sAnims_MenuWindow).cast());
static sMonMarkings_Gfx: Table<CArray<u8, 2048>> =
    Table((&raw const crate::data::mon_markings::sMonMarkings_Gfx).cast());
static sMonMarkings_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::mon_markings::sMonMarkings_Pal).cast());
static sOamData_8x8: Table<OamData> =
    Table((&raw const crate::data::mon_markings::sOamData_8x8).cast());
static sOamData_MarkingCombo: Table<OamData> =
    Table((&raw const crate::data::mon_markings::sOamData_MarkingCombo).cast());
static sOamData_MenuWindow: Table<OamData> =
    Table((&raw const crate::data::mon_markings::sOamData_MenuWindow).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMenu: crate::global::Slot<MonMarkingsMenu> = crate::global::Slot::new();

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
/// `GetWindowFrameTilesPal` with this module's view of its types.
#[inline]
fn GetWindowFrameTilesPal(a0: u8) -> crate::global::Link<TilesPal> {
    // SAFETY: a table in ROM.
    crate::text_window::GetWindowFrameTilesPal(a0).link().cast()
}

/// Relies on:
///
/// `ptr` must stay valid while the menu is in use.
pub fn InitMonMarkingsMenu(ptr: crate::global::Ref<MonMarkingsMenu>) {
    sMenu.follow(crate::global::Loan::to(ptr));
}
fn BufferMenuWindowTiles() {
    let frame: &crate::global::Global<TilesPal> = (GetWindowFrameTilesPal(crate::gl!(
        (crate::save_blocks::save2()).optionsWindowFrameType()
    ) as u8))
    .r();
    crate::gl!((sMenu.r()).frameTiles = crate::gl!(frame.tiles));
    crate::gl!((sMenu.r()).framePalette = crate::gl!(frame.pal));
    crate::gl!((sMenu.r()).tileLoadState = 0);
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).windowSpriteTiles[0])).cast(),
                0x1000800,
            );
        }
    }
}
fn BufferMenuFrameTiles() -> u8 {
    let dest: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(
            (crate::global::Loan::to(crate::gl!(&(sMenu.r()).windowSpriteTiles[0]))
                .at(crate::gl!((sMenu.r()).tileLoadState) as i32 * 0x100))
            .r(),
        );
    match crate::gl!((sMenu.r()).tileLoadState) {
        0 => {
            CpuFastSet(crate::gl!((sMenu.r()).frameTiles).cast(), dest.cast(), 8);
            for i in 0..6u16 {
                CpuFastSet(
                    crate::gl!((sMenu.r()).frameTiles).at(32).cast(),
                    (dest.at(32 * (i as i32 + 1))).cast(),
                    8,
                );
            }
            CpuFastSet(
                crate::gl!((sMenu.r()).frameTiles).at(64).cast(),
                (dest.at(224)).cast(),
                8,
            );
            crate::gl!((sMenu.r()).tileLoadState += 1);
        }
        13 => {
            CpuFastSet(
                crate::gl!((sMenu.r()).frameTiles).at(192).cast(),
                dest.cast(),
                8,
            );
            for i in 0..6u16 {
                CpuFastSet(
                    crate::gl!((sMenu.r()).frameTiles).at(224).cast(),
                    (dest.at(32 * (i as i32 + 1))).cast(),
                    8,
                );
            }
            CpuFastSet(
                crate::gl!((sMenu.r()).frameTiles).at(256).cast(),
                (dest.at(224)).cast(),
                8,
            );
            crate::gl!((sMenu.r()).tileLoadState += 1);
            return FALSE;
        }
        14 => {
            return FALSE;
        }
        _ => {
            CpuFastSet(
                crate::gl!((sMenu.r()).frameTiles).at(96).cast(),
                dest.cast(),
                8,
            );
            for i in 0..6u16 {
                CpuFastSet(
                    crate::gl!((sMenu.r()).frameTiles).at(128).cast(),
                    (dest.at(32 * (i as i32 + 1))).cast(),
                    8,
                );
            }
            CpuFastSet(
                crate::gl!((sMenu.r()).frameTiles).at(160).cast(),
                (dest.at(224)).cast(),
                8,
            );
            crate::gl!((sMenu.r()).tileLoadState += 1);
        }
    }
    TRUE
}
pub fn BufferMonMarkingsMenuTiles() {
    BufferMenuWindowTiles();
    while BufferMenuFrameTiles() != 0 {}
}
pub fn OpenMonMarkingsMenu(markings: u8, x: i16, y: i16) {
    crate::gl!((sMenu.r()).cursorPos = 0);
    crate::gl!((sMenu.r()).markings = markings);
    for i in 0..NUM_MON_MARKINGS {
        crate::gl!(
            (sMenu.r()).markingsArray[i] =
                shr_i32(crate::gl!((sMenu.r()).markings) as i32, i as u32) as u8 & 1
        );
    }
    CreateMonMarkingsMenuSprites(
        x,
        y,
        crate::gl!((sMenu.r()).baseTileTag),
        crate::gl!((sMenu.r()).basePaletteTag),
    );
}
pub fn FreeMonMarkingsMenu() {
    for i in 0..2u16 {
        FreeSpriteTilesByTag(crate::gl!((sMenu.r()).baseTileTag) + i);
        FreeSpritePaletteByTag(crate::gl!((sMenu.r()).basePaletteTag) + i);
    }
    let mut i: u16 = 0;
    while i < 2 {
        if crate::gl!((sMenu.r()).windowSprites[i]).is_null() {
            return;
        }
        DestroySprite(crate::gl!((sMenu.r()).windowSprites[i]).r());
        crate::gl!((sMenu.r()).windowSprites[i] = crate::global::Link::NULL);
        i += 1;
    }
    for i in 0..NUM_MON_MARKINGS {
        if crate::gl!((sMenu.r()).markingSprites[i]).is_null() {
            return;
        }
        DestroySprite(crate::gl!((sMenu.r()).markingSprites[i]).r());
        crate::gl!((sMenu.r()).markingSprites[i] = crate::global::Link::NULL);
    }
    if !crate::gl!((sMenu.r()).cursorSprite).is_null() {
        DestroySprite(crate::gl!((sMenu.r()).cursorSprite).r());
        crate::gl!((sMenu.r()).cursorSprite = crate::global::Link::NULL);
    }
    if !crate::gl!((sMenu.r()).textSprite).is_null() {
        DestroySprite(crate::gl!((sMenu.r()).textSprite).r());
        crate::gl!((sMenu.r()).textSprite = crate::global::Link::NULL);
    }
}
pub fn HandleMonMarkingsMenuInput() -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
        PlaySE(SE_SELECT);
        if ({
            crate::gl!((sMenu.r()).cursorPos -= 1);
            crate::gl!((sMenu.r()).cursorPos)
        }) < 0
        {
            crate::gl!((sMenu.r()).cursorPos = SELECTION_CANCEL);
        }
        return TRUE;
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
        PlaySE(SE_SELECT);
        if ({
            crate::gl!((sMenu.r()).cursorPos += 1);
            crate::gl!((sMenu.r()).cursorPos)
        }) > SELECTION_CANCEL
        {
            crate::gl!((sMenu.r()).cursorPos = 0);
        }
        return TRUE;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        match crate::gl!((sMenu.r()).cursorPos) {
            SELECTION_OK => {
                crate::gl!((sMenu.r()).markings = 0);
                for i in 0..NUM_MON_MARKINGS {
                    crate::gl!(
                        (sMenu.r()).markings |=
                            shl_i32(crate::gl!((sMenu.r()).markingsArray[i]) as i32, i as u32)
                                as u8
                    );
                }
                return FALSE;
            }
            SELECTION_CANCEL => {
                return FALSE;
            }
            _ => {}
        }
        crate::gl!(
            (sMenu.r()).markingsArray[crate::gl!((sMenu.r()).cursorPos)] =
                (crate::gl!((sMenu.r()).markingsArray[crate::gl!((sMenu.r()).cursorPos)]) == 0)
                    as u8
        );
        return TRUE;
    }
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_SELECT);
        return FALSE;
    }
    TRUE
}
fn CreateMonMarkingsMenuSprites(x: i16, y: i16, baseTileTag: u16, basePaletteTag: u16) {
    let mut spriteId: u8 = 0;
    let mut sheets: CArray<SpriteSheet, 3> = zeroed();
    sheets[0].data = crate::global::Loan::to(crate::gl!(&(sMenu.r()).windowSpriteTiles[0])).cast();
    sheets[0].size = 0x1000;
    sheets[0].tag = baseTileTag;
    sheets[1].data =
        crate::global::Link::<u8>::table(&crate::data::graphics::gMonMarkingsMenu_Gfx).cast();
    sheets[1].size = 0x320;
    sheets[1].tag = baseTileTag + 1;
    let mut palettes: CArray<SpritePalette, 3> = zeroed();
    palettes[0].data = crate::gl!((sMenu.r()).framePalette).cast();
    palettes[0].tag = basePaletteTag;
    palettes[1].data =
        crate::global::Link::<u16>::table(&crate::data::graphics::gMonMarkingsMenu_Pal);
    palettes[1].tag = basePaletteTag + 1;
    let mut template: SpriteTemplate = zeroed();
    template.tileTag = baseTileTag;
    template.paletteTag = basePaletteTag;
    template.oam = crate::global::Rom::of(&*sOamData_MenuWindow);
    template.anims = crate::global::Rom::of(&sAnims_MenuWindow[0]);
    template.images = crate::global::Rom::NULL;
    template.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    template.callback = Some(SpriteCB_Dummy);
    LoadSpriteSheets(crate::global::Loan::items(&mut sheets));
    LoadSpritePalettes(crate::global::Loan::items(&mut palettes));
    let mut i: u16 = 0;
    while i < 2 {
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const template)
            },
            x + 32,
            y + 32,
            1,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(
                (sMenu.r()).windowSprites[i] =
                    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
            );
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), i as u8);
        } else {
            crate::gl!((sMenu.r()).windowSprites[i] = crate::global::Link::NULL);
            return;
        }
        i += 1;
    }
    (*crate::gl!((sMenu.r()).windowSprites[1])).y = y + 96;
    template.tileTag += 1;
    template.paletteTag += 1;
    template.anims = crate::global::Rom::of(&sAnims_MenuSprite[0]);
    template.callback = Some(SpriteCB_Marking);
    template.oam = crate::global::Rom::of(&*sOamData_8x8);
    for i in 0..NUM_MON_MARKINGS {
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const template)
            },
            x + 32,
            y + 16 + 16 * i as i16,
            0,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(
                (sMenu.r()).markingSprites[i] =
                    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
            );
            crate::gl!(gSprites[spriteId].data[0] = i as i16);
        } else {
            crate::gl!((sMenu.r()).markingSprites[i] = crate::global::Link::NULL);
            return;
        }
    }
    template.callback = Some(SpriteCallbackDummy);
    spriteId = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const template)
        },
        0,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            (sMenu.r()).textSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        crate::gl!((crate::gl!((sMenu.r()).textSprite).r()).oam.set_shape(0));
        crate::gl!((crate::gl!((sMenu.r()).textSprite).r()).oam.set_size(2));
        StartSpriteAnim(crate::gl!((sMenu.r()).textSprite).r(), ANIM_TEXT);
        crate::gl!((crate::gl!((sMenu.r()).textSprite).r()).x = x + 32);
        crate::gl!((crate::gl!((sMenu.r()).textSprite).r()).y = y + 80);
        CalcCenterToCornerVec(
            crate::gl!((sMenu.r()).textSprite).r(),
            1,
            2,
            ST_OAM_AFFINE_OFF as u8,
        );
    } else {
        crate::gl!((sMenu.r()).textSprite = crate::global::Link::NULL);
    }
    template.callback = Some(SpriteCB_Cursor);
    spriteId = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const template)
        },
        x + 12,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            (sMenu.r()).cursorSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        crate::gl!((crate::gl!((sMenu.r()).cursorSprite).r()).data[0] = y + 16);
        StartSpriteAnim(crate::gl!((sMenu.r()).cursorSprite).r(), ANIM_CURSOR);
    } else {
        crate::gl!((sMenu.r()).cursorSprite = crate::global::Link::NULL);
    }
}
pub(crate) fn SpriteCB_Dummy(sprite: &crate::global::Global<Sprite>) {}
pub(crate) fn SpriteCB_Marking(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sMenu.r()).markingsArray[crate::gl!(sprite.data[sMarkingId])]) != 0 {
        StartSpriteAnim(sprite, 2 * crate::gl!(sprite.data[sMarkingId]) as u8 + 1);
    } else {
        StartSpriteAnim(sprite, 2 * crate::gl!(sprite.data[sMarkingId]) as u8);
    }
}
pub(crate) fn SpriteCB_Cursor(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.y =
            16 * crate::gl!((sMenu.r()).cursorPos) as i16 + crate::gl!(sprite.data[sCursorYOffset])
    );
}
pub fn CreateMonMarkingAllCombosSprite(
    tileTag: u16,
    paletteTag: u16,
    mut palette: crate::global::Link<u16>,
) -> crate::global::Link<Sprite> {
    if palette.is_null() {
        palette = crate::global::Link::first(&sMonMarkings_Pal);
    }
    CreateMarkingComboSprite(tileTag, paletteTag, palette, 16)
}
pub fn CreateMonMarkingComboSprite(
    tileTag: u16,
    paletteTag: u16,
    mut palette: crate::global::Link<u16>,
) -> crate::global::Link<Sprite> {
    if palette.is_null() {
        palette = crate::global::Link::first(&sMonMarkings_Pal);
    }
    CreateMarkingComboSprite(tileTag, paletteTag, palette, 1)
}
pub(crate) fn CreateMarkingComboSprite(
    tileTag: u16,
    paletteTag: u16,
    palette: crate::global::Link<u16>,
    size: u16,
) -> crate::global::Link<Sprite> {
    let mut template: SpriteTemplate = zeroed();
    let mut sheet: SpriteSheet = zeroed();
    sheet.data = crate::global::Rom::of(&*sMonMarkings_Gfx).link().cast();
    sheet.size = 0x80;
    sheet.tag = tileTag;
    let mut sprPalette: SpritePalette = zeroed();
    sprPalette.data = palette.cast();
    sprPalette.tag = paletteTag;
    template.tileTag = tileTag;
    template.paletteTag = paletteTag;
    template.oam = crate::global::Rom::of(&*sOamData_MarkingCombo);
    template.anims = crate::global::Rom::of(&sAnims_MarkingCombo[0]);
    template.images = crate::global::Rom::NULL;
    template.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    template.callback = Some(SpriteCB_Dummy);
    sheet.size = size * 0x80;
    LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
    LoadSpritePalette(crate::global::Loan::of(&mut sprPalette));
    let spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const template)
        },
        0,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        return crate::global::Loan::to(crate::gl!(&gSprites[spriteId]));
    } else {
        return crate::global::Link::NULL;
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub fn UpdateMonMarkingTiles(markings: u8, dest: crate::global::Link<u8>) {
    RequestDma3Copy(
        crate::global::Rom::of(&sMonMarkings_Gfx[markings as i32 * 0x80])
            .link()
            .cast(),
        dest.cast(),
        0x80,
        0x10,
    );
}
