//! Translated from `src/pokemon_icon.c` by tools/rustport/c2rs.py.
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

use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::mail_data::MailSpeciesToSpecies;
use crate::palette::LoadPalette;
#[allow(unused_imports)]
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::RequestSpriteCopy;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, IndexOfSpritePaletteTag};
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
// Data tables (translate with cdata.py): gMonIconTable gMonIconPaletteIndices gMonIconPaletteTable sMonIconOamData sAnim_0 sAnim_1 sAnim_2 sAnim_3 sAnim_4 sMonIconAnims sAffineAnim_0 sAffineAnim_1 sMonIconAffineAnims sSpriteImageSizes

/// `struct MonIconSpriteTemplate`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MonIconSpriteTemplate {
    pub oam: crate::global::Link<OamData>,
    pub image: crate::global::Link<u8>,
    pub anims: crate::global::Rom<crate::global::Rom<AnimCmd>>,
    pub affineAnims: crate::global::Rom<crate::global::Rom<AffineAnimCmd>>,
    pub callback: Option<fn(crate::global::Ref<Sprite>)>,
    pub paletteTag: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MonIconSpriteTemplate {}

unsafe impl Sync for MonIconSpriteTemplate {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<MonIconSpriteTemplate>() == 24);
    assert!(offset_of!(MonIconSpriteTemplate, oam) == 0);
    assert!(offset_of!(MonIconSpriteTemplate, image) == 4);
    assert!(offset_of!(MonIconSpriteTemplate, anims) == 8);
    assert!(offset_of!(MonIconSpriteTemplate, affineAnims) == 12);
    assert!(offset_of!(MonIconSpriteTemplate, callback) == 16);
    assert!(offset_of!(MonIconSpriteTemplate, paletteTag) == 20);
};

const INVALID_ICON_SPECIES: u16 = 260;

static gMonIconPaletteIndices: Table<CArray<u8, 440>> =
    Table::of(&crate::data::pokemon_icon::gMonIconPaletteIndices);
static gMonIconPaletteTable: Table<CArray<SpritePalette, 6>> =
    Table::of(&crate::data::pokemon_icon::gMonIconPaletteTable);
pub(crate) static gMonIconTable: Table<CArray<crate::global::Link<u8>, 440>> =
    Table::of(&crate::data::pokemon_icon::gMonIconTable);
static sMonIconAffineAnims: Table<CArray<crate::global::Rom<AffineAnimCmd>, 2>> =
    Table::of(&crate::data::pokemon_icon::sMonIconAffineAnims);
static sMonIconAnims: Table<CArray<crate::global::Rom<AnimCmd>, 5>> =
    Table::of(&crate::data::pokemon_icon::sMonIconAnims);
static sMonIconOamData: Table<OamData> = Table::of(&crate::data::pokemon_icon::sMonIconOamData);
static sSpriteImageSizes: Table<CArray<CArray<u16, 4>, 3>> =
    Table::of(&crate::data::pokemon_icon::sSpriteImageSizes);

pub fn CreateMonIcon(
    species: u16,
    callback: Option<fn(crate::global::Ref<Sprite>)>,
    x: i16,
    y: i16,
    subpriority: u8,
    personality: u32,
    handleDeoxys: u32,
) -> u8 {
    let mut iconTemplate: MonIconSpriteTemplate = zeroed();
    iconTemplate.oam = crate::global::Rom::of(&*sMonIconOamData).link();
    iconTemplate.image = GetMonIconPtr(species, personality, handleDeoxys);
    iconTemplate.anims = crate::global::Rom::of(&sMonIconAnims[0]);
    iconTemplate.affineAnims = crate::global::Rom::of(&sMonIconAffineAnims[0]);
    iconTemplate.callback = callback;
    iconTemplate.paletteTag = POKE_ICON_BASE_PAL_TAG + gMonIconPaletteIndices[species] as u16;
    if species > NUM_SPECIES {
        iconTemplate.paletteTag = POKE_ICON_BASE_PAL_TAG;
    }
    let spriteId: u8 = CreateMonIconSprite(
        crate::global::Loan::of(&mut iconTemplate),
        x,
        y,
        subpriority,
    );
    UpdateMonIconFrame(crate::gl!(&gSprites[spriteId]));
    spriteId
}
pub fn CreateMonIconNoPersonality(
    species: u16,
    callback: Option<fn(crate::global::Ref<Sprite>)>,
    x: i16,
    y: i16,
    subpriority: u8,
    handleDeoxys: u32,
) -> u8 {
    let mut iconTemplate: MonIconSpriteTemplate = zeroed();
    iconTemplate.oam = crate::global::Rom::of(&*sMonIconOamData).link();
    iconTemplate.image = crate::global::Link::NULL;
    iconTemplate.anims = crate::global::Rom::of(&sMonIconAnims[0]);
    iconTemplate.affineAnims = crate::global::Rom::of(&sMonIconAffineAnims[0]);
    iconTemplate.callback = callback;
    iconTemplate.paletteTag = POKE_ICON_BASE_PAL_TAG + gMonIconPaletteIndices[species] as u16;
    iconTemplate.image = GetMonIconTiles(species, handleDeoxys);
    let spriteId: u8 = CreateMonIconSprite(
        crate::global::Loan::of(&mut iconTemplate),
        x,
        y,
        subpriority,
    );
    UpdateMonIconFrame(crate::gl!(&gSprites[spriteId]));
    spriteId
}
pub fn GetIconSpecies(species: u16, personality: u32) -> u16 {
    let mut result: u16 = 0;
    if species == SPECIES_UNOWN {
        let mut letter: u16 = GetUnownLetterByPersonality(personality);
        if letter == 0 {
            letter = SPECIES_UNOWN;
        } else {
            letter += 412;
        }
        result = letter;
    } else {
        if species > NUM_SPECIES {
            result = INVALID_ICON_SPECIES;
        } else {
            result = species;
        }
    }
    result
}
#[unsafe(no_mangle)]
pub fn GetUnownLetterByPersonality(personality: u32) -> u16 {
    if personality == 0 {
        return 0;
    } else {
        return (((personality & 0x03000000) >> 18
            | (personality & 0x00030000) >> 12
            | (personality & 0x00000300) >> 6
            | (personality & 0x00000003))
            % 28) as u16;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetIconSpeciesNoPersonality(mut species: u16) -> u16 {
    let mut value: u16 = 0;
    if MailSpeciesToSpecies(species, crate::global::Loan::of(&mut value)) == SPECIES_UNOWN {
        if value == 0 {
            value += SPECIES_UNOWN;
        } else {
            value += 412;
        }
        return value;
    } else {
        if species > NUM_SPECIES {
            species = INVALID_ICON_SPECIES;
        }
        return GetIconSpecies(species, 0);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetMonIconPtr(species: u16, personality: u32, handleDeoxys: u32) -> crate::global::Link<u8> {
    GetMonIconTiles(GetIconSpecies(species, personality), handleDeoxys)
}
pub fn FreeAndDestroyMonIconSprite(sprite: &crate::global::Global<Sprite>) {
    FreeAndDestroyMonIconSprite_(sprite);
}
pub fn LoadMonIconPalettes() {
    for i in 0..6u8 {
        LoadSpritePalette(crate::global::Rom::of(&gMonIconPaletteTable[i]).link());
    }
}
pub fn SafeLoadMonIconPalette(mut species: u16) {
    if species > NUM_SPECIES {
        species = INVALID_ICON_SPECIES;
    }
    let palIndex: u8 = gMonIconPaletteIndices[species];
    if IndexOfSpritePaletteTag(gMonIconPaletteTable[palIndex].tag) == 0xFF {
        LoadSpritePalette(crate::global::Rom::of(&gMonIconPaletteTable[palIndex]).link());
    }
}
pub fn LoadMonIconPalette(species: u16) {
    let palIndex: u8 = gMonIconPaletteIndices[species];
    if IndexOfSpritePaletteTag(gMonIconPaletteTable[palIndex].tag) == 0xFF {
        LoadSpritePalette(crate::global::Rom::of(&gMonIconPaletteTable[palIndex]).link());
    }
}
pub fn FreeMonIconPalettes() {
    for i in 0..6u8 {
        FreeSpritePaletteByTag(gMonIconPaletteTable[i].tag);
    }
}
pub fn SafeFreeMonIconPalette(mut species: u16) {
    if species > NUM_SPECIES {
        species = INVALID_ICON_SPECIES;
    }
    let palIndex: u8 = gMonIconPaletteIndices[species];
    FreeSpritePaletteByTag(gMonIconPaletteTable[palIndex].tag);
}
pub fn FreeMonIconPalette(species: u16) {
    let palIndex: u8 = gMonIconPaletteIndices[species];
    FreeSpritePaletteByTag(gMonIconPaletteTable[palIndex].tag);
}
pub fn SpriteCB_MonIcon(sprite: &crate::global::Global<Sprite>) {
    UpdateMonIconFrame(sprite);
}
pub fn GetMonIconTiles(species: u16, handleDeoxys: u32) -> crate::global::Link<u8> {
    let mut iconSprite: crate::global::Loan<'_, u8> = gMonIconTable[species];
    if species == SPECIES_DEOXYS as u16 && handleDeoxys == TRUE as u32 {
        iconSprite =
            crate::global::Link::<u8>::mapped((0x400 + iconSprite.ptr() as usize as u32) as usize);
    }
    iconSprite
}
pub fn TryLoadAllMonIconPalettesAtOffset(mut offset: u16) {
    if offset <= 160 {
        for i in 0..6i32 {
            LoadPalette(gMonIconPaletteTable[i].data.cast(), offset, 32);
            offset += 16;
        }
    }
}
pub fn GetValidMonIconPalIndex(mut species: u16) -> u8 {
    if species > NUM_SPECIES {
        species = INVALID_ICON_SPECIES;
    }
    gMonIconPaletteIndices[species]
}
pub fn GetMonIconPaletteIndexFromSpecies(species: u16) -> u8 {
    gMonIconPaletteIndices[species]
}
pub fn GetValidMonIconPalettePtr(mut species: u16) -> crate::global::Link<u16> {
    if species > NUM_SPECIES {
        species = INVALID_ICON_SPECIES;
    }
    // SAFETY: a table in ROM.
    gMonIconPaletteTable[gMonIconPaletteIndices[species]].data
}
pub fn UpdateMonIconFrame(sprite: &crate::global::Global<Sprite>) -> u8 {
    let mut result: u8 = 0;
    if crate::gl!(sprite.animDelayCounter()) == 0 {
        let frame: i16 = crate::gl!(sprite.anims)
            .at(crate::gl!(sprite.animNum))
            .get()
            .at(crate::gl!(sprite.animCmdIndex))
            .get()
            .frame()
            .imageValue() as i16;
        match frame {
            -1 => {}
            -2 => {
                crate::gl!(sprite.animCmdIndex = 0);
            }
            _ => {
                RequestSpriteCopy(
                    (crate::gl!(sprite.images))
                        .link()
                        .cast::<u8>()
                        .at(sSpriteImageSizes[crate::gl!(sprite.oam.shape())]
                            [crate::gl!(sprite.oam.size())] as i32
                            * frame as i32)
                        .rom(),
                    {
                        crate::global::Link::<u8>::video(
                            (OBJ_VRAM0 + crate::gl!(sprite.oam.tileNum()) as i32 * 32) as usize,
                        )
                    },
                    sSpriteImageSizes[crate::gl!(sprite.oam.shape())]
                        [crate::gl!(sprite.oam.size())],
                );
                crate::gl!(
                    sprite.set_animDelayCounter(
                        crate::gl!(sprite.anims)
                            .at(crate::gl!(sprite.animNum))
                            .get()
                            .at(crate::gl!(sprite.animCmdIndex))
                            .get()
                            .frame()
                            .duration() as u8,
                    )
                );
                crate::gl!(sprite.animCmdIndex += 1);
                result = crate::gl!(sprite.animCmdIndex);
            }
        }
    } else {
        crate::gl!(sprite.set_animDelayCounter(crate::gl!(sprite.animDelayCounter()) - 1));
    }
    result
}
/// Holds the size of a sprite's picture while a sprite is made or destroyed:
/// only `size` is read, and the sprite can keep the address.
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SIZE_ONLY_IMAGE: crate::global::Global<SpriteFrameImage> =
    crate::global::Global::new(SpriteFrameImage {
        data: crate::global::Link::NULL,
        size: 0,
    });

pub(crate) fn CreateMonIconSprite(
    iconTemplate: crate::global::Loan<'_, MonIconSpriteTemplate>,
    x: i16,
    y: i16,
    subpriority: u8,
) -> u8 {
    crate::gl!(
        SIZE_ONLY_IMAGE.size =
            sSpriteImageSizes[(*(*iconTemplate).oam).shape()][(*(*iconTemplate).oam).size()]
    );
    let mut spriteTemplate: SpriteTemplate = zeroed();
    spriteTemplate.tileTag = TAG_NONE;
    spriteTemplate.paletteTag = (*iconTemplate).paletteTag;
    spriteTemplate.oam = (*iconTemplate).oam.rom();
    spriteTemplate.anims = (*iconTemplate).anims;
    spriteTemplate.images = crate::global::Loan::to(&SIZE_ONLY_IMAGE).rom();
    spriteTemplate.affineAnims = (*iconTemplate).affineAnims;
    spriteTemplate.callback = (*iconTemplate).callback;
    let spriteId: u8 = CreateSprite(
        crate::global::Loan::of(&mut spriteTemplate).rom(),
        x,
        y,
        subpriority,
    );
    crate::gl!(gSprites[spriteId].set_animPaused(TRUE));
    crate::gl!(gSprites[spriteId].set_animBeginning(FALSE as u16));
    crate::gl!(gSprites[spriteId].images = (*iconTemplate).image.rom().cast());
    spriteId
}
fn FreeAndDestroyMonIconSprite_(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        SIZE_ONLY_IMAGE.size =
            sSpriteImageSizes[crate::gl!(sprite.oam.shape())][crate::gl!(sprite.oam.size())]
    );
    crate::gl!(sprite.images = crate::global::Loan::to(&SIZE_ONLY_IMAGE).rom());
    DestroySprite(sprite);
}
pub fn SetPartyHPBarSprite(sprite: &crate::global::Global<Sprite>, animNum: u8) {
    crate::gl!(sprite.animNum = animNum);
    crate::gl!(sprite.set_animDelayCounter(0));
    crate::gl!(sprite.animCmdIndex = 0);
}
