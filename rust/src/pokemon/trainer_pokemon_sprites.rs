//! Standalone Pokémon and trainer picture sprites (outside battle): decode
//! the picture into a heap buffer, point a sprite at it, and free both later.
//! Up to eight such pictures can exist at once.

use crate::decompress::{
    DecompressPicFromTable, LoadCompressedSpritePalette, LoadSpecialPokePic,
    LoadSpecialPokePic_DontHandleDeoxys,
};
use crate::ffi::{
    CompressedSpritePalette, CompressedSpriteSheet, OamData, RomPtr, ST_OAM_4BPP,
    ST_OAM_AFFINE_NORMAL, ST_OAM_OBJ_NORMAL, ST_OAM_SQUARE, SpriteTemplate, set_oam_palette_num,
    sprite,
};
use crate::malloc::{Alloc, Free};
use crate::sprite::{
    CreateSprite, DestroySprite, FreeSpritePaletteByTag, GetSpritePaletteTagByPaletteNum,
    gDummySpriteAffineAnimTable,
};
use crate::window::{BlitBitmapRectToWindow, GetWindowAttribute};

const PICS_COUNT: usize = 8;
const PIC_SPRITE_SIZE: u32 = 0x800;
const MAX_PIC_FRAMES: u32 = 4;
const MON_PIC_SIZE: u32 = 0x800;
const MAX_MON_PIC_FRAMES: u32 = 4;
const TRAINER_PIC_SIZE: u32 = 0x800;
const MAX_TRAINER_PIC_FRAMES: u32 = 4;
const TRAINER_PIC_WIDTH: u16 = 64;
const TRAINER_PIC_HEIGHT: u16 = 64;
const TAG_NONE: u16 = 0xffff;
const F_MON_PIC_NO_AFFINE: u8 = 0x80;
const MON_PIC_AFFINE_BACK: u8 = 0;
const MON_PIC_AFFINE_FRONT: u8 = 1;
const MON_PIC_AFFINE_NONE: u8 = 3;
const FACILITY_CLASS_BRENDAN: usize = 0x3c;
const FACILITY_CLASS_MAY: usize = 0x3f;
const MALE: u8 = 0;
const WINDOW_TILE_DATA: u8 = 7;
const PLTT_SIZE_4BPP: u16 = 0x20;
const OBJ_PLTT_OFFSET: u16 = 0x100;
const SHEET_SIZE: usize = 8;
const FAILED: u16 = 0xffff;

/// `struct SpriteFrameImage { const void *data; u16 size; }`
#[repr(C, align(4))]
struct SpriteFrameImage {
    data: crate::global::Rom<u8>,
    size: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SpriteFrameImage {}

/// `struct PicData`, 12 bytes.
#[repr(C, align(4))]
#[derive(Clone, Copy)]
struct PicData {
    frames: crate::global::Link<u8>,
    images: crate::global::Link<SpriteFrameImage>,
    palette_tag: u16,
    sprite_id: u8,
    active: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PicData {}

const DUMMY_PIC: PicData = PicData {
    frames: crate::global::Link::NULL,
    images: crate::global::Link::NULL,
    palette_tag: 0,
    sprite_id: 0,
    active: 0,
};

static OAM_NORMAL: OamData = OamData::simple(ST_OAM_SQUARE, 3, 0);
static OAM_AFFINE: OamData = OamData::new(
    ST_OAM_AFFINE_NORMAL,
    ST_OAM_OBJ_NORMAL,
    ST_OAM_4BPP,
    ST_OAM_SQUARE,
    3,
    0,
);

/// `sCreatingSpriteTemplate`: zero-initialised storage like the original
/// (EWRAM is not loaded from ROM), filled in before each use.
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static CREATING_TEMPLATE: crate::global::Global<crate::ffi::Align4<[u8; 24]>> =
    crate::global::Global::new(crate::ffi::Align4([0; 24]));

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SPRITE_PICS: crate::global::Global<[PicData; PICS_COUNT]> =
    crate::global::Global::new([DUMMY_PIC; PICS_COUNT]);

/// `GetMonSpritePalFromSpeciesAndPersonality` with this module's view of its types.
#[inline]
fn GetMonSpritePalFromSpeciesAndPersonality(a0: u16, a1: u32, a2: u32) -> crate::global::Rom<u32> {
    {
        crate::pokemon::GetMonSpritePalFromSpeciesAndPersonality(a0, a1, a2)
            .rom()
            .cast()
    }
}
/// `GetMonSpritePalStructFromOtIdPersonality` with this module's view of its types.
#[inline]
fn GetMonSpritePalStructFromOtIdPersonality(
    a0: u16,
    a1: u32,
    a2: u32,
) -> crate::global::Rom<CompressedSpritePalette> {
    {
        crate::pokemon::GetMonSpritePalStructFromOtIdPersonality(a0, a1, a2)
            .rom()
            .cast()
    }
}
/// `LoadCompressedPalette` with this module's view of its types.
#[inline]
fn LoadCompressedPalette(a0: crate::global::View<'_, u32>, a1: u16, a2: u16) {
    {
        crate::palette::LoadCompressedPalette(a0.link().cast(), a1, a2);
    }
}

fn dummy_pic_sprite_callback(_sprite: &crate::global::Global<crate::types::Sprite>) {}

#[inline]
fn template() -> crate::global::Link<SpriteTemplate> {
    // SAFETY: a global.
    crate::global::Loan::to(crate::gl!(&CREATING_TEMPLATE)).cast()
}

#[inline]
fn pics() -> crate::global::Link<PicData> {
    // SAFETY: a global.
    crate::global::Loan::to(crate::gl!(&SPRITE_PICS)).cast()
}

#[inline]
fn sheet(
    table: crate::global::Rom<CompressedSpriteSheet>,
    index: u16,
) -> crate::global::Rom<CompressedSpriteSheet> {
    table
        .cast::<u8>()
        .wrapping_add(usize::from(index) * SHEET_SIZE)
        .cast()
}

#[inline]
fn trainer_palette(index: u16) -> crate::global::Rom<CompressedSpritePalette> {
    unsafe {
        // SAFETY: a table in ROM.
        crate::global::Rom::new(
            (&raw const (*crate::c::view::<CompressedSpritePalette, _>(
                &crate::data::data_tables::gTrainerFrontPicPaletteTable,
            )))
                .cast::<u8>()
                .wrapping_add(usize::from(index) * SHEET_SIZE)
                .cast(),
        )
    }
}

#[unsafe(no_mangle)]
pub fn ResetAllPicSprites() -> u16 {
    for i in 0..PICS_COUNT {
        {
            pics().add(i).write(DUMMY_PIC)
        };
    }
    0
}

fn decompress_pic(
    pic_id: u16,
    personality: u32,
    is_front_pic: u8,
    dest: crate::global::Loan<'_, u8>,
    is_trainer: bool,
    ignore_deoxys: bool,
) -> bool {
    if !is_trainer {
        let table = if is_front_pic != 0 {
            &raw const (*crate::c::view::<CompressedSpriteSheet, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            ))
        } else {
            &raw const (*crate::c::view::<CompressedSpriteSheet, _>(
                &crate::data::data_tables::gMonBackPicTable,
            ))
        };
        let src = {
            sheet(
                {
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(table)
                    }
                },
                pic_id,
            )
        };
        let species = i32::from(pic_id);
        if ignore_deoxys {
            {
                LoadSpecialPokePic_DontHandleDeoxys(src, dest, species, personality, is_front_pic)
            };
        } else {
            {
                LoadSpecialPokePic(src, dest, species, personality, is_front_pic)
            };
        }
    } else {
        // Trainer back pics aren't compressed; decompressing them works only
        // because the bytes where a header would be are all zero. Kept as is.
        let table = if is_front_pic != 0 {
            &raw const (*crate::c::view::<CompressedSpriteSheet, _>(
                &crate::data::data_tables::gTrainerFrontPicTable,
            ))
        } else {
            &raw const (*crate::c::view::<CompressedSpriteSheet, _>(
                &crate::data::data_tables::gTrainerBackPicTable,
            ))
        };
        {
            DecompressPicFromTable(
                sheet(
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(table)
                    },
                    pic_id,
                ),
                dest,
                i32::from(pic_id),
            )
        };
    }
    false
}

fn load_palette_by_tag_or_slot(
    species: u16,
    ot_id: u32,
    personality: u32,
    palette_slot: u8,
    palette_tag: u16,
    is_trainer: bool,
) {
    {
        (*template()).palette_tag = palette_tag
    };
    let offset = OBJ_PLTT_OFFSET + u16::from(palette_slot) * 16;
    match (is_trainer, palette_tag == TAG_NONE) {
        (false, true) => LoadCompressedPalette(
            GetMonSpritePalFromSpeciesAndPersonality(species, ot_id, personality),
            offset,
            PLTT_SIZE_4BPP,
        ),
        (false, false) => LoadCompressedSpritePalette(GetMonSpritePalStructFromOtIdPersonality(
            species,
            ot_id,
            personality,
        )),
        (true, true) => {
            LoadCompressedPalette(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new((*trainer_palette(species)).data)
                },
                offset,
                PLTT_SIZE_4BPP,
            )
        }
        (true, false) => LoadCompressedSpritePalette(trainer_palette(species)),
    }
}

fn load_palette_by_slot(
    species: u16,
    ot_id: u32,
    personality: u32,
    palette_slot: u8,
    is_trainer: bool,
) {
    let offset = u16::from(palette_slot) * 16;
    let src = if is_trainer {
        (*trainer_palette(species)).data
    } else {
        (GetMonSpritePalFromSpeciesAndPersonality(species, ot_id, personality)).as_ptr()
    };
    {
        LoadCompressedPalette(
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(src)
                }
            },
            offset,
            PLTT_SIZE_4BPP,
        )
    };
}

fn free_slot() -> Option<usize> {
    (0..PICS_COUNT).find(|&i| { (*pics().add(i)).active } == 0)
}

/// Allocates the frame buffer and the image table pointing into it.
fn alloc_frames(
    frame_size: u32,
    frames: u32,
) -> Option<(
    crate::global::Link<u8>,
    crate::global::Link<SpriteFrameImage>,
)> {
    let frame_pics = { Alloc(frame_size * frames) };
    if frame_pics.is_null() {
        return None;
    }
    let images = { Alloc(8 * frames) }.cast::<SpriteFrameImage>();
    if images.is_null() {
        {
            Free(frame_pics)
        };
        return None;
    }
    Some((
        unsafe {
            // SAFETY: memory just taken from the heap.
            crate::global::Link::new(frame_pics)
        },
        unsafe {
            // SAFETY: memory just taken from the heap.
            crate::global::Link::new(images)
        },
    ))
}

fn fill_images(
    frame_pics: crate::global::Link<u8>,
    images: crate::global::Loan<'_, SpriteFrameImage>,
    frame_size: u32,
    frames: u32,
) {
    for j in 0..frames {
        let image = SpriteFrameImage {
            data: frame_pics.at(frame_size * j).rom(),
            size: frame_size as u16,
        };
        {
            *images.at(j as usize) = image
        };
    }
}

fn finish_pic(
    slot: usize,
    frame_pics: crate::global::Link<u8>,
    images: crate::global::Ref<SpriteFrameImage>,
    x: i16,
    y: i16,
    palette_slot: u8,
    palette_tag: u16,
) -> u16 {
    let sprite_id = { CreateSprite(template().rom().cast(), x, y, 0) };
    if palette_tag == TAG_NONE {
        {
            set_oam_palette_num(sprite(usize::from(sprite_id)), palette_slot)
        };
    }
    let pic = PicData {
        frames: frame_pics,
        images: crate::global::Loan::to(images),
        palette_tag,
        sprite_id,
        active: 1,
    };
    {
        pics().add(slot).write(pic)
    };
    u16::from(sprite_id)
}

#[allow(clippy::too_many_arguments)]
fn create_pic_sprite(
    species: u16,
    ot_id: u32,
    personality: u32,
    is_front_pic: u8,
    x: i16,
    y: i16,
    palette_slot: u8,
    palette_tag: u16,
    is_trainer: bool,
    ignore_deoxys: bool,
) -> u16 {
    let Some(slot) = free_slot() else {
        return FAILED;
    };
    let Some((frame_pics, images)) = ({ alloc_frames(PIC_SPRITE_SIZE, MAX_PIC_FRAMES) }) else {
        return FAILED;
    };
    if {
        decompress_pic(
            species,
            personality,
            is_front_pic,
            frame_pics,
            is_trainer,
            ignore_deoxys,
        )
    } {
        return FAILED;
    }
    {
        fill_images(frame_pics, images, PIC_SPRITE_SIZE, MAX_PIC_FRAMES)
    };

    let mut t = template();
    {
        (*t).tile_tag = TAG_NONE;
        (*t).oam = &raw const OAM_NORMAL;
        (*t).anims = if is_trainer {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                (&raw const (*(&raw const crate::data::data_tables::gTrainerFrontAnimsPtrTable)
                    .cast::<[*const RomPtr<crate::ffi::AnimCmd>; 1]>()))
                    .cast::<*const RomPtr<crate::ffi::AnimCmd>>()
                    .read()
            }
        } else {
            (&raw const (*crate::c::view::<u8, _>(&crate::data::data_tables::gAnims_MonPic))).cast()
        };
        (*t).images = images.ptr().cast();
        (*t).affine_anims = (&raw const gDummySpriteAffineAnimTable).cast();
        (*t).callback = dummy_pic_sprite_callback;
    }
    {
        load_palette_by_tag_or_slot(
            species,
            ot_id,
            personality,
            palette_slot,
            palette_tag,
            is_trainer,
        )
    };
    {
        finish_pic(
            slot,
            frame_pics,
            images.r(),
            x,
            y,
            palette_slot,
            palette_tag,
        )
    }
}

#[unsafe(no_mangle)]
pub fn CreateMonPicSprite_Affine(
    species: u16,
    ot_id: u32,
    personality: u32,
    mut flags: u8,
    x: i16,
    y: i16,
    palette_slot: u8,
    palette_tag: u16,
) -> u16 {
    let Some(slot) = free_slot() else {
        return FAILED;
    };
    let frame_pics = { Alloc(MON_PIC_SIZE * MAX_MON_PIC_FRAMES) };
    if frame_pics.is_null() {
        return FAILED;
    }
    let kind = if flags & F_MON_PIC_NO_AFFINE != 0 {
        flags &= !F_MON_PIC_NO_AFFINE;
        MON_PIC_AFFINE_NONE
    } else {
        flags
    };
    let images = { Alloc(8 * MAX_MON_PIC_FRAMES) }.cast::<SpriteFrameImage>();
    if images.is_null() {
        {
            Free(frame_pics)
        };
        return FAILED;
    }
    // The remaining flags double as isFrontPic, as in the original.
    if {
        decompress_pic(
            species,
            personality,
            flags,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(frame_pics)
            },
            false,
            false,
        )
    } {
        return FAILED;
    }
    {
        fill_images(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(frame_pics)
            },
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(images)
            },
            MON_PIC_SIZE,
            MAX_MON_PIC_FRAMES,
        )
    };

    let mut t = template();
    {
        (*t).tile_tag = TAG_NONE;
        (*t).anims = unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw const (*(&raw const crate::data::data_tables::gMonFrontAnimsPtrTable)
                .cast::<[*const RomPtr<crate::ffi::AnimCmd>; 1]>()))
                .cast::<*const RomPtr<crate::ffi::AnimCmd>>()
                .add(usize::from(species))
                .read()
        };
        (*t).images = images.cast();
        let (affine, oam): (crate::global::Rom<u8>, crate::global::Rom<OamData>) = match kind {
            MON_PIC_AFFINE_FRONT => (
                crate::global::Rom::of(crate::c::view::<u8, _>(
                    &crate::data::data_tables::gAffineAnims_BattleSpriteOpponentSide,
                )),
                crate::global::Rom::of(&OAM_AFFINE),
            ),
            MON_PIC_AFFINE_BACK => (
                crate::global::Rom::of(crate::c::view::<u8, _>(
                    &crate::data::data_tables::gAffineAnims_BattleSpritePlayerSide,
                )),
                crate::global::Rom::of(&OAM_AFFINE),
            ),
            _ => (
                crate::global::Rom::of(&gDummySpriteAffineAnimTable).cast(),
                crate::global::Rom::of(&OAM_NORMAL),
            ),
        };
        (*t).affine_anims = affine.as_ptr().cast();
        (*t).oam = oam.as_ptr();
        (*t).callback = dummy_pic_sprite_callback;
    }
    {
        load_palette_by_tag_or_slot(
            species,
            ot_id,
            personality,
            palette_slot,
            palette_tag,
            false,
        )
    };
    {
        finish_pic(
            slot,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(frame_pics)
            },
            crate::global::cell(images),
            x,
            y,
            palette_slot,
            palette_tag,
        )
    }
}

fn free_and_destroy_pic_sprite(sprite_id: u16) -> u16 {
    let Some(slot) = (0..PICS_COUNT).find(|&i| u16::from((*pics().add(i)).sprite_id) == sprite_id)
    else {
        return FAILED;
    };
    let pic = { pics().add(slot).read() };
    let s = { sprite(usize::from(sprite_id)) };
    if pic.palette_tag != TAG_NONE {
        let palette_num = { s.add(5).read() } >> 4;
        {
            FreeSpritePaletteByTag(GetSpritePaletteTagByPaletteNum(palette_num))
        };
    }
    {
        DestroySprite(s.seen())
    };
    {
        Free(pic.frames.ptr())
    };
    {
        Free(pic.images.ptr().cast())
    };
    {
        pics().add(slot).write(DUMMY_PIC)
    };
    0
}

#[allow(clippy::too_many_arguments)]
fn create_trainer_card_sprite(
    species: u16,
    ot_id: u32,
    personality: u32,
    is_front_pic: u8,
    dest_x: u16,
    dest_y: u16,
    palette_slot: u8,
    window_id: u8,
    is_trainer: bool,
) -> u16 {
    let frame_pics = { Alloc(TRAINER_PIC_SIZE * MAX_TRAINER_PIC_FRAMES) };
    if frame_pics.is_null() || {
        decompress_pic(
            species,
            personality,
            is_front_pic,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(frame_pics)
            },
            is_trainer,
            false,
        )
    } {
        return FAILED;
    }
    {
        BlitBitmapRectToWindow(
            window_id,
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(frame_pics)
            },
            0,
            0,
            TRAINER_PIC_WIDTH,
            i32::from(TRAINER_PIC_HEIGHT),
            dest_x,
            dest_y,
            TRAINER_PIC_WIDTH,
            TRAINER_PIC_HEIGHT,
        )
    };
    {
        load_palette_by_slot(species, ot_id, personality, palette_slot, is_trainer)
    };
    {
        Free(frame_pics)
    };
    0
}

#[unsafe(no_mangle)]
pub fn CreateMonPicSprite_HandleDeoxys(
    species: u16,
    ot_id: u32,
    personality: u32,
    is_front_pic: u8,
    x: i16,
    y: i16,
    palette_slot: u8,
    palette_tag: u16,
) -> u16 {
    {
        create_pic_sprite(
            species,
            ot_id,
            personality,
            is_front_pic,
            x,
            y,
            palette_slot,
            palette_tag,
            false,
            false,
        )
    }
}

#[unsafe(no_mangle)]
pub fn FreeAndDestroyMonPicSprite(sprite_id: u16) -> u16 {
    free_and_destroy_pic_sprite(sprite_id)
}

/// Unused (FRLG only).
#[unsafe(no_mangle)]
pub fn CreateTrainerCardMonIconSprite(
    species: u16,
    ot_id: u32,
    personality: u32,
    is_front_pic: u8,
    dest_x: u16,
    dest_y: u16,
    palette_slot: u8,
    window_id: u8,
) -> u16 {
    {
        create_trainer_card_sprite(
            species,
            ot_id,
            personality,
            is_front_pic,
            dest_x,
            dest_y,
            palette_slot,
            window_id,
            false,
        )
    }
}

#[unsafe(no_mangle)]
pub fn CreateTrainerPicSprite(
    species: u16,
    is_front_pic: u8,
    x: i16,
    y: i16,
    palette_slot: u8,
    palette_tag: u16,
) -> u16 {
    {
        create_pic_sprite(
            species,
            0,
            0,
            is_front_pic,
            x,
            y,
            palette_slot,
            palette_tag,
            true,
            false,
        )
    }
}

#[unsafe(no_mangle)]
pub fn FreeAndDestroyTrainerPicSprite(sprite_id: u16) -> u16 {
    free_and_destroy_pic_sprite(sprite_id)
}

#[unsafe(no_mangle)]
pub fn CreateTrainerCardTrainerPicSprite(
    species: u16,
    is_front_pic: u8,
    dest_x: u16,
    dest_y: u16,
    palette_slot: u8,
    window_id: u8,
) -> u16 {
    {
        create_trainer_card_sprite(
            species,
            0,
            0,
            is_front_pic,
            dest_x,
            dest_y,
            palette_slot,
            window_id,
            true,
        )
    }
}

#[unsafe(no_mangle)]
pub fn PlayerGenderToFrontTrainerPicId_Debug(gender: u8, get_class: u8) -> u16 {
    if get_class == 1 {
        let class = if gender != MALE {
            FACILITY_CLASS_MAY
        } else {
            FACILITY_CLASS_BRENDAN
        };
        return u16::from({
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                (&raw const (*crate::c::view::<u8, _>(
                    &crate::data::pokemon::gFacilityClassToPicIndex,
                )))
                    .add(class)
                    .read()
            }
        });
    }
    u16::from(gender)
}

/// `LoadPicSpriteInWindow`: unused in Emerald, kept for completeness.
#[allow(dead_code)]
fn load_pic_sprite_in_window(
    species: u16,
    ot_id: u32,
    personality: u32,
    is_front_pic: u8,
    palette_slot: u8,
    window_id: u8,
    is_trainer: bool,
) -> u16 {
    let tiles = { GetWindowAttribute(window_id, WINDOW_TILE_DATA) } as usize as *mut u8;
    if {
        decompress_pic(
            species,
            personality,
            is_front_pic,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(tiles)
            },
            false,
            false,
        )
    } {
        return FAILED;
    }
    {
        load_palette_by_slot(species, ot_id, personality, palette_slot, is_trainer)
    };
    0
}
