//! Translated from `src/item_menu_icons.c` by tools/rustport/c2rs.py.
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
    clippy::no_effect,
    unused_variables
)]

use crate::berry::IsEnigmaBerryValid;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::item_icon::AddItemIconSprite;
use crate::item_menu::gBagMenu;
use crate::menu_helpers::{
    CreateSwapLineSprites, SetSwapLineSpritesInvisibility, UpdateSwapLineSpritesPos,
};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
/// `LoadCompressedSpritePalette` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePalette(a0: &crate::global::Global<CompressedSpritePalette>) {
    crate::decompress::LoadCompressedSpritePalette(crate::global::View::of_cell(a0).cast());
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
// The C's names for task and sprite data slots.
const sPocketId: usize = 0;
// Data tables (translate with cdata.py): sRotatingBall_Pal sRotatingBall_Gfx sCherryUnused sCherryUnused_Pal sBagOamData sSpriteAnim_Bag_Closed sSpriteAnim_Bag_Items sSpriteAnim_Bag_KeyItems sSpriteAnim_Bag_Pokeballs sSpriteAnim_Bag_TMsHMs sSpriteAnim_Bag_Berries sBagSpriteAnimTable sSpriteAffineAnim_BagNormal sSpriteAffineAnim_BagShake sBagAffineAnimCmds gBagMaleSpriteSheet gBagFemaleSpriteSheet gBagPaletteTable sBagSpriteTemplate sRotatingBallOamData sSpriteAffineAnim_RotatingBallStationary sRotatingBallSpriteAnimTable sSpriteAffineAnim_RotatingBallRotation1 sSpriteAffineAnim_RotatingBallRotation2 sRotatingBallAnimCmds sRotatingBallAnimCmds_FullRotation sRotatingBallTable sRotatingBallPaletteTable sRotatingBallSpriteTemplate sBerryPicOamData sBerryPicRotatingOamData sAnim_BerryPic sBerryPicSpriteAnimTable sBerryPicSpriteImageTable sBerryPicSpriteTemplate sSpriteAffineAnim_BerryPicRotation1 sSpriteAffineAnim_BerryPicRotation2 sBerryPicRotatingAnimCmds sBerryPicRotatingSpriteTemplate sBerryPicTable gBerryCheckCircleSpriteSheet gBerryCheckCirclePaletteTable sBerryCheckCircleOamData sSpriteAnim_BerryCheckCircle sBerryCheckCircleSpriteAnimTable sBerryCheckCircleSpriteTemplate

/// `struct CompressedTilesPal`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompressedTilesPal {
    pub tiles: crate::global::Link<u32>,
    pub pal: crate::global::Link<u32>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for CompressedTilesPal {}

unsafe impl Sync for CompressedTilesPal {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<CompressedTilesPal>() == 8);
    assert!(offset_of!(CompressedTilesPal, tiles) == 0);
    assert!(offset_of!(CompressedTilesPal, pal) == 4);
};

const ANIM_BAG_NORMAL: u8 = 0;
const ANIM_BAG_SHAKE: u8 = 1;
const TAG_BAG_GFX: u16 = 100;
const TAG_BERRY_PIC_PAL: u16 = 30020;
const TAG_ITEM_ICON: u16 = 102;

static sBagSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::item_menu_icons::sBagSpriteTemplate).cast());
static sBerryCheckCircleSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::item_menu_icons::sBerryCheckCircleSpriteTemplate).cast());
static sBerryPicRotatingSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::item_menu_icons::sBerryPicRotatingSpriteTemplate).cast());
static sBerryPicSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::item_menu_icons::sBerryPicSpriteTemplate).cast());
static sBerryPicTable: Table<CArray<CompressedTilesPal, 43>> =
    Table((&raw const crate::data::item_menu_icons::sBerryPicTable).cast());
static sRotatingBallAnimCmds: Table<CArray<crate::global::Rom<AffineAnimCmd>, 1>> =
    Table((&raw const crate::data::item_menu_icons::sRotatingBallAnimCmds).cast());
static sRotatingBallAnimCmds_FullRotation: Table<CArray<crate::global::Rom<AffineAnimCmd>, 1>> =
    Table((&raw const crate::data::item_menu_icons::sRotatingBallAnimCmds_FullRotation).cast());
static sRotatingBallPaletteTable: Table<SpritePalette> =
    Table((&raw const crate::data::item_menu_icons::sRotatingBallPaletteTable).cast());
static sRotatingBallSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::item_menu_icons::sRotatingBallSpriteTemplate).cast());
static sRotatingBallTable: Table<SpriteSheet> =
    Table((&raw const crate::data::item_menu_icons::sRotatingBallTable).cast());

pub fn RemoveBagSprite(id: u8) {
    let mut spriteId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).spriteIds[id]));
    if *spriteId != SPRITE_NONE {
        FreeSpriteTilesByTag(id as u16 + TAG_BAG_GFX);
        FreeSpritePaletteByTag(id as u16 + TAG_BAG_GFX);
        FreeSpriteOamMatrix({
            let gl_i0 = *spriteId;
            crate::gl!(&gSprites[gl_i0])
        });
        DestroySprite({
            let gl_i1 = *spriteId;
            crate::gl!(&gSprites[gl_i1])
        });
        *spriteId = SPRITE_NONE;
    }
}
pub fn AddBagVisualSprite(bagPocketId: u8) {
    let mut spriteId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).spriteIds[0]));
    *spriteId = CreateSprite(crate::global::Rom::of(&*sBagSpriteTemplate), 68, 66, 0);
    SetBagVisualPocketId(bagPocketId, FALSE);
}
pub fn SetBagVisualPocketId(bagPocketId: u8, isSwitchingPockets: u8) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i2 = crate::gl!((gBagMenu.r()).spriteIds[0]);
        crate::gl!(&gSprites[gl_i2])
    };
    if isSwitchingPockets != 0 {
        crate::gl!(sprite.y2 = -5);
        crate::gl!(sprite.callback = Some(SpriteCB_BagVisualSwitchingPockets));
        crate::gl!(sprite.data[sPocketId] = bagPocketId as i16 + 1);
        StartSpriteAnim(sprite, POCKET_NONE);
    } else {
        StartSpriteAnim(sprite, bagPocketId + 1);
    }
}
pub(crate) fn SpriteCB_BagVisualSwitchingPockets(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.y2) != 0 {
        crate::gl!(sprite.y2 += 1);
    } else {
        StartSpriteAnim(sprite, crate::gl!(sprite.data[sPocketId]) as u8);
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub fn ShakeBagSprite() {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i3 = crate::gl!((gBagMenu.r()).spriteIds[0]);
        crate::gl!(&gSprites[gl_i3])
    };
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        StartSpriteAffineAnim(sprite, ANIM_BAG_SHAKE);
        crate::gl!(sprite.callback = Some(SpriteCB_ShakeBagSprite));
    }
}
pub(crate) fn SpriteCB_ShakeBagSprite(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        StartSpriteAffineAnim(sprite, ANIM_BAG_NORMAL);
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub fn AddSwitchPocketRotatingBallSprite(rotationDirection: i16) {
    let mut spriteId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).spriteIds[1]));
    LoadSpriteSheet(crate::global::Rom::of(&*sRotatingBallTable).link());
    LoadSpritePalette(crate::global::Rom::of(&*sRotatingBallPaletteTable).link());
    *spriteId = CreateSprite(
        crate::global::Rom::of(&*sRotatingBallSpriteTemplate),
        16,
        16,
        0,
    );
    {
        let gl_i4 = *spriteId;
        crate::gl!(gSprites[gl_i4].data[0] = rotationDirection)
    };
}
fn UpdateSwitchPocketRotatingBallCoords(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.centerToCornerVecX =
            crate::gl!(sprite.data[1]) as i8 - ((crate::gl!(sprite.data[3]) as i8 + 1) & 1)
    );
    crate::gl!(
        sprite.centerToCornerVecY =
            crate::gl!(sprite.data[1]) as i8 - ((crate::gl!(sprite.data[3]) as i8 + 1) & 1)
    );
}
pub(crate) fn SpriteCB_SwitchPocketRotatingBallInit(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    if crate::gl!(sprite.data[0]) == -1 {
        crate::gl!(sprite.affineAnims = crate::global::Rom::of(&sRotatingBallAnimCmds[0]));
    } else {
        crate::gl!(
            sprite.affineAnims = crate::global::Rom::of(&sRotatingBallAnimCmds_FullRotation[0])
        );
    }
    InitSpriteAffineAnim(sprite);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.centerToCornerVecX) as i16);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.centerToCornerVecY) as i16);
    UpdateSwitchPocketRotatingBallCoords(sprite);
    crate::gl!(sprite.callback = Some(SpriteCB_SwitchPocketRotatingBallContinue));
}
pub(crate) fn SpriteCB_SwitchPocketRotatingBallContinue(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[3] += 1);
    UpdateSwitchPocketRotatingBallCoords(sprite);
    if crate::gl!(sprite.data[3]) == 16 {
        RemoveBagSprite(ITEMMENUSPRITE_BALL);
    }
}
pub fn AddBagItemIconSprite(itemId: u16, id: u8) {
    let mut spriteId: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(gBagMenu.r()).spriteIds[id as i32 + ITEMMENUSPRITE_ITEM]
    ));
    if *spriteId == SPRITE_NONE {
        FreeSpriteTilesByTag(id as u16 + TAG_ITEM_ICON);
        FreeSpritePaletteByTag(id as u16 + TAG_ITEM_ICON);
        let iconSpriteId: u8 =
            AddItemIconSprite(id as u16 + TAG_ITEM_ICON, id as u16 + TAG_ITEM_ICON, itemId);
        if iconSpriteId != MAX_SPRITES {
            *spriteId = iconSpriteId;
            crate::gl!(gSprites[iconSpriteId].x2 = 24);
            crate::gl!(gSprites[iconSpriteId].y2 = 88);
        }
    }
}
pub fn RemoveBagItemIconSprite(id: u8) {
    RemoveBagSprite(id + ITEMMENUSPRITE_ITEM as u8);
}
pub fn CreateItemMenuSwapLine() {
    CreateSwapLineSprites(
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).spriteIds[4])),
        ITEMMENU_SWAP_LINE_LENGTH,
    );
}
pub fn SetItemMenuSwapLineInvisibility(invisible: u8) {
    SetSwapLineSpritesInvisibility(
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).spriteIds[4])),
        ITEMMENU_SWAP_LINE_LENGTH,
        invisible,
    );
}
pub fn UpdateItemMenuSwapLinePos(y: u8) {
    UpdateSwapLineSpritesPos(
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).spriteIds[4])),
        136,
        120,
        (y as u16 + 1) * 16,
    );
}
fn ArrangeBerryGfx(mut src: crate::global::Loan<'_, u8>, mut dest: crate::global::Loan<'_, u8>) {
    memset(dest.cast(), 0, 0x800);
    dest = dest.cast::<u8>().at(256).cast();
    for i in 0..6u8 {
        dest = dest.cast::<u8>().at(32).cast();
        for j in 0..6u8 {
            memcpy(dest.cast(), src.cast(), 0x20);
            dest = dest.cast::<u8>().at(32).cast();
            src = src.cast::<u8>().at(32).cast();
        }
        if i != 5 {
            dest = dest.cast::<u8>().at(32).cast();
        }
    }
}
pub(crate) fn LoadBerryGfx(berryId: u8) {
    let mut pal: CompressedSpritePalette = zeroed();
    if berryId == 42 {
        IsEnigmaBerryValid();
        0;
    }
    pal.data = sBerryPicTable[berryId].pal.cast();
    pal.tag = TAG_BERRY_PIC_PAL;
    LoadCompressedSpritePalette(crate::global::lend(&mut pal));
    LZDecompressWram(
        sBerryPicTable[berryId].tiles,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[4096])).cast(),
    );
    ArrangeBerryGfx(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[4096])).cast(),
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
}
pub fn CreateBerryTagSprite(id: u8, x: i16, y: i16) -> u8 {
    LoadBerryGfx(id);
    CreateSprite(crate::global::Rom::of(&*sBerryPicSpriteTemplate), x, y, 0)
}
pub fn FreeBerryTagSpritePalette() {
    FreeSpritePaletteByTag(TAG_BERRY_PIC_PAL);
}
pub fn CreateSpinningBerrySprite(berryId: u8, x: u8, y: u8, startAffine: u8) -> u8 {
    FreeSpritePaletteByTag(TAG_BERRY_PIC_PAL);
    LoadBerryGfx(berryId);
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sBerryPicRotatingSpriteTemplate),
        x as i16,
        y as i16,
        0,
    );
    if startAffine == TRUE {
        StartSpriteAffineAnim(crate::gl!(&gSprites[spriteId]), 1);
    }
    spriteId
}
pub fn CreateBerryFlavorCircleSprite(x: i16) -> u8 {
    CreateSprite(
        crate::global::Rom::of(&*sBerryCheckCircleSpriteTemplate),
        x,
        116,
        0,
    )
}
