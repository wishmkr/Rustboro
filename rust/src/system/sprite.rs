//! Sprites: the object layer, its animation state machines and the OAM
//! buffer that is shipped to hardware every frame.
//!
//! A sprite is handled as a `Ref<Sprite>`, a cell in `gSprites`. The tables
//! it points to (animations, images, template, subsprites) are `Rom<T>`s:
//! whoever makes one promises that it points to such a table. As in C, the
//! indices into them are the game's and are not checked.

#![allow(dangerous_implicit_autorefs)]

use crate::c::CArray;
use crate::ffi::{AnimCmd, CpuSet, OamData, RomBytes, RomPtr};
use crate::gl;
use crate::global::{Global, Ref, Rom};
use crate::types::{
    AffineAnimCmd, AffineAnimFrameCmd, AffineAnimState, AnimCmd as AnimWord, OamMatrix, Sprite,
    SpriteFrameImage, SpritePalette, SpriteSheet, SpriteTemplate, SubspriteTable,
};
use core::sync::atomic::{Ordering, compiler_fence};

pub const MAX_SPRITES: usize = 64;
pub const OAM_MATRIX_COUNT: usize = 32;
const TOTAL_OBJ_TILE_COUNT: u16 = 1024;
const MAX_SPRITE_COPY_REQUESTS: usize = 64;
const TAG_NONE: u16 = 0xffff;
const TILE_SIZE_4BPP: u16 = 32;

const OBJ_VRAM0: usize = 0x0601_0000;
const OAM: usize = 0x0700_0000;
const OAM_BUFFER_BYTES: usize = 1024;
const OBJ_PLTT_OFFSET: u16 = 256;
const PLTT_SIZE_4BPP: u16 = 32;
const NO_ANCHOR: i32 = 2048;

const DISPLAY_WIDTH: i16 = 240;
const DISPLAY_HEIGHT: i16 = 160;

const ST_OAM_SQUARE: u32 = 0;
const ST_OAM_V_RECTANGLE: u32 = 2;
const ST_OAM_AFFINE_OFF: u32 = 0;
const ST_OAM_AFFINE_ON_MASK: u32 = 1;
const ST_OAM_AFFINE_DOUBLE: u32 = 3;
const ST_OAM_AFFINE_DOUBLE_MASK: u8 = 2;
const ST_OAM_SIZE_3: u32 = 3;

const SUBSPRITES_OFF: u8 = 0;
const SUBSPRITES_ON: u8 = 1;
const SUBSPRITES_IGNORE_PRIORITY: u8 = 2;

const ANIM_LOOP: i16 = -3;
const ANIM_JUMP: i16 = -2;
const ANIM_END: i16 = -1;
const AFFINE_ANIM_LOOP: i16 = 0x7ffd;
const AFFINE_ANIM_JUMP: i16 = 0x7ffe;
const AFFINE_ANIM_END: i16 = 0x7fff;
/// `union AffineAnimCmd` is eight bytes: two scales, a rotation and a
/// duration, or a type plus a count/target.
const AFFINE_CMD_SIZE: usize = 8;

/// The anchor coordinates live in general-purpose data slots 6 and 7.
const ANCHOR_X_SLOT: usize = 6;
const ANCHOR_Y_SLOT: usize = 7;

/// `struct SpriteCopyRequest`
#[repr(C)]
#[derive(Clone, Copy)]
struct SpriteCopyRequest {
    src: crate::global::Rom<u8>,
    dest: crate::global::Link<u8>,
    size: u16,
}

const NO_COPY_REQUEST: SpriteCopyRequest = SpriteCopyRequest {
    src: crate::global::Rom::NULL,
    dest: crate::global::Link::NULL,
    size: 0,
};

/// BIOS `ObjAffineSet` uses the APCS layout. These structures are word
/// aligned, and the three-halfword source is padded to eight bytes.
#[repr(C, align(4))]
struct ObjAffineSource([i16; 3]);

// ------------------------------------------------------------ static data

/// Vectors from a sprite's centre to its top-left corner, by shape and size.
/// Stored unsigned because the original reads them into a `u8` and doubles
/// them there, which relies on the wraparound.
static CENTER_TO_CORNER_VEC_TABLE: [[[u8; 2]; 4]; 3] = [
    // square
    [[0xfc, 0xfc], [0xf8, 0xf8], [0xf0, 0xf0], [0xe0, 0xe0]],
    // horizontal rectangle
    [[0xf8, 0xfc], [0xf0, 0xfc], [0xf0, 0xf8], [0xe0, 0xf0]],
    // vertical rectangle
    [[0xfc, 0xf8], [0xfc, 0xf0], [0xf8, 0xf0], [0xf0, 0xe0]],
];

/// Sprite dimensions in pixels, indexed by shape then size.
static OAM_DIMENSIONS: [[[u8; 2]; 4]; 3] = [
    [[8, 8], [16, 16], [32, 32], [64, 64]],
    [[16, 8], [32, 8], [32, 16], [64, 32]],
    [[8, 16], [8, 32], [16, 32], [32, 64]],
];

/// `DUMMY_OAM_DATA`: parked off-screen at the lowest priority.
/// y = 160, x = 304, priority = 3.
#[unsafe(no_mangle)]
pub static gDummyOamData: OamData = OamData([0xa0, 0x00, 0x30, 0x01, 0x00, 0x0c, 0x00, 0x00]);

static DUMMY_ANIM: AnimCmd = AnimCmd(ANIM_END as u16 as u32);

#[unsafe(no_mangle)]
pub static gDummySpriteAnimTable: [RomPtr<AnimCmd>; 1] = [RomPtr(&raw const DUMMY_ANIM)];

/// An eight-byte affine command whose type halfword is AFFINE_ANIM_END.
/// Word aligned like the C union: the type is read with a halfword load, and
/// at an odd address the ARM returns a rotated value, which is not END, so
/// every sprite using the dummy table would run garbage affine frames.
static DUMMY_AFFINE_ANIM: RomBytes<AFFINE_CMD_SIZE> = RomBytes([0xff, 0x7f, 0, 0, 0, 0, 0, 0]);

/// The table of a sprite without animations, as [`SpriteTemplate`]s take it.
#[inline(always)]
pub fn no_anims() -> &'static crate::c::CArray<crate::global::Rom<crate::types::AnimCmd>, 1> {
    // SAFETY: `RomPtr` and `Rom` are both one pointer; it is to an end command.
    unsafe { &*(&raw const gDummySpriteAnimTable).cast() }
}

/// [`no_anims`], for affine ones.
#[inline(always)]
pub fn no_affine_anims()
-> &'static crate::c::CArray<crate::global::Rom<crate::types::AffineAnimCmd>, 1> {
    // SAFETY: as above.
    unsafe { &*(&raw const gDummySpriteAffineAnimTable).cast() }
}

#[unsafe(no_mangle)]
pub static gDummySpriteAffineAnimTable: [RomPtr<u8>; 1] = [RomPtr(DUMMY_AFFINE_ANIM.as_ptr())];

#[unsafe(no_mangle)]
pub static gDummySpriteTemplate: crate::ffi::SpriteTemplate = crate::ffi::SpriteTemplate {
    tile_tag: 0,
    palette_tag: TAG_NONE,
    oam: &raw const gDummyOamData,
    anims: (&raw const gDummySpriteAnimTable).cast(),
    images: core::ptr::null(),
    affine_anims: (&raw const gDummySpriteAffineAnimTable).cast(),
    callback: SpriteCallbackDummy,
};

// SAFETY: the dummies above, as the types the sprites have.
pub const DUMMY_ANIMS: Rom<Rom<AnimWord>> = crate::global::Rom::of(&gDummySpriteAnimTable).cast();
// SAFETY: as above.
pub const DUMMY_AFFINE_ANIMS: Rom<Rom<AffineAnimCmd>> =
    crate::global::Rom::of(&gDummySpriteAffineAnimTable).cast();
// SAFETY: as above; the two types have the same layout.
pub const DUMMY_TEMPLATE: Rom<SpriteTemplate> =
    crate::global::Rom::of(&gDummySpriteTemplate).cast();

// ------------------------------------------------------------------- state

// iwram bss
static SPRITE_TILE_RANGE_TAGS: Global<CArray<u16, MAX_SPRITES>> =
    Global::new(CArray([0; MAX_SPRITES]));
/// First tile and tile count.
static SPRITE_TILE_RANGES: Global<CArray<[u16; 2], MAX_SPRITES>> =
    Global::new(CArray([[0; 2]; MAX_SPRITES]));
static AFFINE_ANIM_STATES: Global<[AffineAnimState; OAM_MATRIX_COUNT]> =
    Global::new(crate::c::zeroed());
static SPRITE_PALETTE_TAGS: Global<CArray<u16, 16>> = Global::new(CArray([0; 16]));

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gOamMatrixAllocBitmap: Global<u32> = Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gReservedSpritePaletteCount: Global<u8> = Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
/// The sprites, and one more (MAX_SPRITES + 1) that stays unused, as in C.
pub static gSprites: Global<crate::c::CArray<crate::types::Sprite, 65>> =
    Global::new(crate::c::zeroed());
const _: () = assert!(MAX_SPRITES + 1 == 65);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SPRITE_PRIORITIES: Global<CArray<u16, MAX_SPRITES>> = Global::new(CArray([0; MAX_SPRITES]));

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SPRITE_ORDER: Global<crate::ffi::Align4<[u8; MAX_SPRITES]>> =
    Global::new(crate::ffi::Align4([0; MAX_SPRITES]));

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SHOULD_PROCESS_SPRITE_COPY_REQUESTS: Global<u8> = Global::new(0);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SPRITE_COPY_REQUEST_COUNT: Global<u8> = Global::new(0);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SPRITE_COPY_REQUESTS: Global<[SpriteCopyRequest; MAX_SPRITE_COPY_REQUESTS]> =
    Global::new([NO_COPY_REQUEST; MAX_SPRITE_COPY_REQUESTS]);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gOamLimit: Global<u8> = Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gReservedSpriteTileCount: Global<u16> = Global::new(0);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SPRITE_TILE_ALLOC_BITMAP: Global<crate::ffi::Align4<[u8; 128]>> =
    Global::new(crate::ffi::Align4([0; 128]));

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSpriteCoordOffsetX: Global<i16> = Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSpriteCoordOffsetY: Global<i16> = Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gOamMatrices: Global<crate::ffi::Align4<[[i16; 4]; OAM_MATRIX_COUNT]>> =
    Global::new(crate::ffi::Align4([[0; 4]; OAM_MATRIX_COUNT]));

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAffineAnimsDisabled: Global<u8> = Global::new(0);

// -------------------------------------------------------------- accessors

fn in_use(sprite: &crate::global::Global<Sprite>) -> bool {
    gl!(sprite.inUse()) != 0
}

fn is_affine(sprite: &crate::global::Global<Sprite>) -> bool {
    gl!(sprite.oam.affineMode()) & ST_OAM_AFFINE_ON_MASK != 0
}

fn dummy_oam() -> crate::types::OamData {
    // SAFETY: both are the eight bytes of an OAM entry.
    unsafe { core::mem::transmute(gDummyOamData.0) }
}

/// `sSpriteTileAllocBitmap` helpers. Tiles past the last one don't exist:
/// C would touch the memory after the bitmap.
#[inline]
fn tile_byte(n: u16) -> u8 {
    let i = n as usize / 8;
    if i < 128 {
        gl!((SPRITE_TILE_ALLOC_BITMAP).0[i])
    } else {
        0
    }
}

#[inline]
fn set_tile_byte(n: u16, value: u8) {
    let i = n as usize / 8;
    if i < 128 {
        gl!((SPRITE_TILE_ALLOC_BITMAP).0[i] = value);
    }
}

fn tile_is_allocated(n: u16) -> bool {
    (tile_byte(n) >> (n % 8)) & 1 != 0
}

fn alloc_tile(n: u16) {
    set_tile_byte(n, tile_byte(n) | (1 << (n % 8)));
}

fn free_tile(n: u16) {
    set_tile_byte(n, tile_byte(n) & !(1 << (n % 8)));
}

/// `CpuCopy16(src, dest, size)`
///
/// Relies on:
///
/// `src` and `dest` must be valid for `size` bytes.
fn cpu_copy16(src: crate::global::View<'_, u8>, dest: crate::global::Loan<'_, u8>, size: u16) {
    // SAFETY: the caller's.
    {
        CpuSet(src.cast(), dest.cast(), u32::from(size) / 2 & 0x1f_ffff)
    };
}

/// `ObjAffineSet` for one matrix.
fn obj_affine_set(x_scale: i16, y_scale: i16, rotation: u16) -> OamMatrix {
    let src = ObjAffineSource([x_scale, y_scale, rotation as i16]);
    let mut result: OamMatrix = crate::c::zeroed();
    // The BIOS reads one source and writes four halfwords two bytes
    // apart, which is the matrix.
    crate::syscall::ObjAffineSet(
        crate::global::View::lent(&src).cast(),
        crate::global::Loan::of(&mut result).cast(),
        1,
        2,
    );
    result
}

/// `gOamMatrices[matrixNum]`; the number is five bits wide.
fn matrix(matrix_num: u8) -> [i16; 4] {
    let i = matrix_num as usize % OAM_MATRIX_COUNT;
    gl!((gOamMatrices).0[i])
}

fn set_matrix(matrix_num: u8, m: [i16; 4]) {
    let i = matrix_num as usize;
    if i < OAM_MATRIX_COUNT {
        gl!((gOamMatrices).0[i] = m);
    }
}

fn affine_state(matrix_num: u8) -> Ref<AffineAnimState> {
    let i = matrix_num as usize % OAM_MATRIX_COUNT;
    gl!(&AFFINE_ANIM_STATES[i])
}

// ------------------------------------------------------------------- API

#[unsafe(no_mangle)]
pub fn SpriteCallbackDummy(_sprite: &crate::global::Global<Sprite>) {}

#[unsafe(no_mangle)]
pub fn ResetSpriteData() {
    ResetOamRange(0, 128);
    ResetAllSprites();
    ClearSpriteCopyRequests();
    ResetAffineAnimData();
    FreeSpriteTileRanges();
    gOamLimit.set(64);
    gReservedSpriteTileCount.set(0);
    AllocSpriteTiles(0);
    gSpriteCoordOffsetX.set(0);
    gSpriteCoordOffsetY.set(0);
}

/// Relies on:
///
/// Every sprite's callback must be one that can be called on it now.
fn run_callback(sprite: Ref<Sprite>) {
    if let Some(callback) = gl!(sprite.callback) {
        // SAFETY: the caller's.
        {
            callback(sprite)
        };
    }
    if in_use(sprite) {
        AnimateSprite(sprite);
    }
}

/// Relies on:
///
/// Every sprite's callback must be one that can be called on it now.
#[unsafe(no_mangle)]
pub fn AnimateSprites() {
    for i in 0..MAX_SPRITES {
        let sprite = gl!(&gSprites[i]);
        if in_use(sprite) {
            // SAFETY: the caller's.
            {
                run_callback(sprite)
            };
        }
    }
}

#[unsafe(no_mangle)]
pub fn BuildOamBuffer() {
    UpdateOamCoords();
    BuildSpritePriorities();
    SortSprites();

    // OAM loading (in the vblank interrupt) is suppressed while the buffer is
    // rebuilt; the fences keep the rebuilding between the two writes.
    let saved = gl!(@at crate::agb_main::gMain; .oamLoadDisabled());
    gl!(@at crate::agb_main::gMain; .set_oamLoadDisabled(1));
    compiler_fence(Ordering::SeqCst);

    AddSpritesToOamBuffer();
    CopyMatricesToOamBuffer();

    compiler_fence(Ordering::SeqCst);
    gl!(@at crate::agb_main::gMain; .set_oamLoadDisabled(saved));
    SHOULD_PROCESS_SPRITE_COPY_REQUESTS.set(1);
}

#[unsafe(no_mangle)]
pub fn UpdateOamCoords() {
    let offset_x = gSpriteCoordOffsetX.get();
    let offset_y = gSpriteCoordOffsetY.get();

    for i in 0..MAX_SPRITES {
        let sprite = gl!(&gSprites[i]);
        if !in_use(sprite) || gl!(sprite.invisible()) != 0 {
            continue;
        }

        let (extra_x, extra_y) = if gl!(sprite.coordOffsetEnabled()) != 0 {
            (offset_x, offset_y)
        } else {
            (0, 0)
        };

        let x = gl!(sprite.x)
            .wrapping_add(gl!(sprite.x2))
            .wrapping_add(i16::from(gl!(sprite.centerToCornerVecX)))
            .wrapping_add(extra_x);
        let y = gl!(sprite.y)
            .wrapping_add(gl!(sprite.y2))
            .wrapping_add(i16::from(gl!(sprite.centerToCornerVecY)))
            .wrapping_add(extra_y);

        gl!(sprite.oam.set_x(x as u16 as u32));
        gl!(sprite.oam.set_y(y as u16 as u32));
    }
}

#[unsafe(no_mangle)]
pub fn BuildSpritePriorities() {
    for i in 0..MAX_SPRITES {
        let sprite = gl!(&gSprites[i]);
        let priority = u16::from(gl!(sprite.subpriority)) | (gl!(sprite.oam.priority()) << 8);
        gl!(SPRITE_PRIORITIES[i] = priority);
    }
}

/// The Y used for sorting: OAM Y wraps at 256, and a double-size affine
/// sprite that is tall enough can be pushed further up still.
fn sort_y(sprite: &crate::global::Global<Sprite>) -> i16 {
    let oam = gl!(sprite.oam);
    let mut y = oam.y() as i16;
    if y >= DISPLAY_HEIGHT {
        y -= 256;
    }

    if oam.affineMode() == ST_OAM_AFFINE_DOUBLE
        && oam.size() == ST_OAM_SIZE_3
        && (oam.shape() == ST_OAM_SQUARE || oam.shape() == ST_OAM_V_RECTANGLE)
        && y > 128
    {
        y -= 256;
    }

    y
}

#[unsafe(no_mangle)]
pub fn SortSprites() {
    // `SPRITE_ORDER` is a permutation of the sprite numbers.
    let order = |i: usize| gl!((SPRITE_ORDER).0[i]) as usize % MAX_SPRITES;

    // Insertion sort by priority, then by screen position.
    for i in 1..MAX_SPRITES {
        let mut j = i;
        while j > 0 {
            let (a, b) = (order(j - 1), order(j));
            let first_priority = gl!(SPRITE_PRIORITIES[a]);
            let second_priority = gl!(SPRITE_PRIORITIES[b]);
            if !(first_priority > second_priority
                || (first_priority == second_priority
                    && sort_y(gl!(&gSprites[a])) < sort_y(gl!(&gSprites[b]))))
            {
                break;
            }

            gl!((SPRITE_ORDER).0[j] = a as u8);
            let k = j - 1;
            gl!((SPRITE_ORDER).0[k] = b as u8);
            j -= 1;
        }
    }
}

#[unsafe(no_mangle)]
pub fn CopyMatricesToOamBuffer() {
    // Each matrix component rides in the affineParam of four OAM entries.
    for i in 0..OAM_MATRIX_COUNT {
        let source = matrix(i as u8);
        for component in 0..4 {
            let entry = 4 * i + component;
            gl!(@at crate::agb_main::gMain; .oamBuffer[entry].affineParam = source[component] as u16);
        }
    }
}

#[unsafe(no_mangle)]
pub fn AddSpritesToOamBuffer() {
    let mut oam_index = 0u8;

    for i in 0..MAX_SPRITES {
        let n = gl!((SPRITE_ORDER).0[i]) as usize % MAX_SPRITES;
        let sprite = gl!(&gSprites[n]);
        if in_use(sprite)
            && gl!(sprite.invisible()) == 0
            && AddSpriteToOamBuffer(sprite, &mut oam_index) != 0
        {
            return;
        }
    }

    // Park the unused entries off-screen.
    ResetOamRange(oam_index, gOamLimit.get());
}

/// Creates a sprite from `template`, which is kept in the sprite.
#[unsafe(no_mangle)]
pub fn CreateSprite(
    template: crate::global::View<'_, SpriteTemplate>,
    x: i16,
    y: i16,
    subpriority: u8,
) -> u8 {
    match (0..MAX_SPRITES).find(|&i| !in_use(gl!(&gSprites[i]))) {
        Some(i) => create_sprite_at(i, template, x, y, subpriority),
        None => MAX_SPRITES as u8,
    }
}

#[unsafe(no_mangle)]
pub fn CreateSpriteAtEnd(
    template: crate::global::View<'_, SpriteTemplate>,
    x: i16,
    y: i16,
    subpriority: u8,
) -> u8 {
    match (0..MAX_SPRITES).rev().find(|&i| !in_use(gl!(&gSprites[i]))) {
        Some(i) => create_sprite_at(i, template, x, y, subpriority),
        None => MAX_SPRITES as u8,
    }
}

#[unsafe(no_mangle)]
pub fn CreateInvisibleSprite(callback: Option<fn(Ref<Sprite>)>) -> u8 {
    let index = CreateSprite(DUMMY_TEMPLATE, 0, 0, 31);
    if index as usize != MAX_SPRITES {
        gl!(gSprites[index as usize].set_invisible(1));
        gl!(gSprites[index as usize].callback = callback);
    }
    index
}

fn create_sprite_at(
    index: usize,
    template: crate::global::View<'_, SpriteTemplate>,
    x: i16,
    y: i16,
    subpriority: u8,
) -> u8 {
    let sprite = gl!(&gSprites[index]);
    let t = template.get();
    ResetSprite(sprite);

    gl!(sprite.set_inUse(1));
    gl!(sprite.set_animBeginning(1));
    gl!(sprite.set_affineAnimBeginning(1));
    gl!(sprite.set_usingSheet(1));

    gl!(sprite.subpriority = subpriority);
    gl!(sprite.oam = t.oam.get());
    gl!(sprite.anims = t.anims);
    gl!(sprite.affineAnims = t.affineAnims);
    // a template on the stack is gone by the time anyone asks for it
    gl!(sprite.template = template.outliving().unwrap_or(DUMMY_TEMPLATE));
    gl!(sprite.callback = t.callback);
    gl!(sprite.x = x);
    gl!(sprite.y = y);

    calc_center_to_corner_vec(sprite);

    if t.tileTag == TAG_NONE {
        gl!(sprite.images = t.images);
        let tile_num = AllocSpriteTiles((t.images.get().size / TILE_SIZE_4BPP) as u8 as u16);
        if tile_num == -1 {
            ResetSprite(sprite);
            return MAX_SPRITES as u8;
        }
        gl!(sprite.oam.set_tileNum(tile_num as u16));
        gl!(sprite.set_usingSheet(0));
        gl!(sprite.sheetTileStart = 0);
    } else {
        gl!(sprite.sheetTileStart = GetSpriteTileStartByTag(t.tileTag));
        SetSpriteSheetFrameTileNum(sprite);
    }

    if is_affine(sprite) {
        InitSpriteAffineAnim(sprite);
    }

    if t.paletteTag != TAG_NONE {
        gl!(sprite
            .oam
            .set_paletteNum(u16::from(IndexOfSpritePaletteTag(t.paletteTag))));
    }

    index as u8
}

/// Relies on:
///
/// The template's callback must be one that can be called on the sprite.
#[unsafe(no_mangle)]
pub fn CreateSpriteAndAnimate(
    template: crate::global::View<'_, SpriteTemplate>,
    x: i16,
    y: i16,
    subpriority: u8,
) -> u8 {
    let index = CreateSprite(template, x, y, subpriority);
    if index as usize != MAX_SPRITES {
        // SAFETY: the caller's.
        {
            run_callback(gl!(&gSprites[index as usize]))
        };
    }
    index
}

#[unsafe(no_mangle)]
pub fn DestroySprite(sprite: &crate::global::Global<Sprite>) {
    if !in_use(sprite) {
        return;
    }

    if gl!(sprite.usingSheet()) == 0 {
        let start = gl!(sprite.oam.tileNum());
        let end = (gl!(sprite.images).get().size / TILE_SIZE_4BPP).wrapping_add(start);
        for i in start..end {
            free_tile(i);
        }
    }

    ResetSprite(sprite);
}

#[unsafe(no_mangle)]
pub fn ResetOamRange(start: u8, end: u8) {
    let dummy = dummy_oam();
    for i in start as usize..(end as usize).min(128) {
        gl!(@at crate::agb_main::gMain; .oamBuffer[i] = dummy);
    }
}

#[unsafe(no_mangle)]
pub fn LoadOam() {
    if gl!(@at crate::agb_main::gMain; .oamLoadDisabled()) == 0 {
        compiler_fence(Ordering::SeqCst);
        CpuSet(
            crate::global::Loan::to(gl!(&@at crate::agb_main::gMain; .oamBuffer))
                .cast::<u8>()
                .rom(),
            crate::global::Link::video(OAM),
            0x0400_0000 | (OAM_BUFFER_BYTES as u32 / 4),
        );
    }
}

#[unsafe(no_mangle)]
pub fn ClearSpriteCopyRequests() {
    SHOULD_PROCESS_SPRITE_COPY_REQUESTS.set(0);
    SPRITE_COPY_REQUEST_COUNT.set(0);
    SPRITE_COPY_REQUESTS.set([NO_COPY_REQUEST; MAX_SPRITE_COPY_REQUESTS]);
}

#[unsafe(no_mangle)]
pub fn ResetOamMatrices() {
    // The identity matrix in 8.8 fixed point.
    gl!((gOamMatrices).0 = [[0x100, 0, 0, 0x100]; OAM_MATRIX_COUNT]);
}

#[unsafe(no_mangle)]
pub fn SetOamMatrix(matrix_num: u8, a: u16, b: u16, c: u16, d: u16) {
    set_matrix(matrix_num, [a as i16, b as i16, c as i16, d as i16]);
}

/// `*sprite = sDummySprite`
#[unsafe(no_mangle)]
pub fn ResetSprite(sprite: &crate::global::Global<Sprite>) {
    sprite.set(crate::c::zeroed());
    gl!(sprite.oam = dummy_oam());
    gl!(sprite.anims = DUMMY_ANIMS);
    gl!(sprite.affineAnims = DUMMY_AFFINE_ANIMS);
    gl!(sprite.template = DUMMY_TEMPLATE);
    gl!(sprite.callback = Some(SpriteCallbackDummy));
    gl!(sprite.x = DISPLAY_WIDTH + 64);
    gl!(sprite.y = DISPLAY_HEIGHT);
    gl!(sprite.subpriority = 0xff);
}

#[unsafe(no_mangle)]
pub fn ResetAllSprites() {
    for i in 0..MAX_SPRITES {
        ResetSprite(gl!(&gSprites[i]));
        gl!((SPRITE_ORDER).0[i] = i as u8);
    }
    // The spare slot past the end is reset too.
    ResetSprite(gl!(&gSprites[MAX_SPRITES]));
}

#[unsafe(no_mangle)]
pub fn CalcCenterToCornerVec(
    sprite: &crate::global::Global<Sprite>,
    shape: u8,
    size: u8,
    affine_mode: u8,
) {
    let entry = CENTER_TO_CORNER_VEC_TABLE[(shape & 3).min(2) as usize][(size & 3) as usize];
    // The originals are negative values held in a u8 and doubled there, so
    // the doubling wraps rather than sign-extending.
    let (mut x, mut y) = (entry[0], entry[1]);
    if affine_mode & ST_OAM_AFFINE_DOUBLE_MASK != 0 {
        x = x.wrapping_mul(2);
        y = y.wrapping_mul(2);
    }

    gl!(sprite.centerToCornerVecX = x as i8);
    gl!(sprite.centerToCornerVecY = y as i8);
}

/// `CalcCenterToCornerVec` for the sprite's own shape, size and mode.
fn calc_center_to_corner_vec(sprite: &crate::global::Global<Sprite>) {
    let oam = gl!(sprite.oam);
    CalcCenterToCornerVec(
        sprite,
        oam.shape() as u8,
        oam.size() as u8,
        oam.affineMode() as u8,
    );
}

#[unsafe(no_mangle)]
pub fn AllocSpriteTiles(tile_count: u16) -> i16 {
    let reserved = gReservedSpriteTileCount.get();

    if tile_count == 0 {
        // Free every unreserved tile.
        for i in reserved..TOTAL_OBJ_TILE_COUNT {
            free_tile(i);
        }
        return 0;
    }

    let mut i = reserved;
    let start;
    loop {
        while tile_is_allocated(i) {
            i += 1;
            if i == TOTAL_OBJ_TILE_COUNT {
                return -1;
            }
        }

        let candidate = i;
        let mut found = 1u16;
        while found != tile_count {
            i += 1;
            if i == TOTAL_OBJ_TILE_COUNT {
                return -1;
            }
            if !tile_is_allocated(i) {
                found += 1;
            } else {
                break;
            }
        }

        if found == tile_count {
            start = candidate;
            break;
        }
    }

    for i in start..tile_count + start {
        alloc_tile(i);
    }

    start as i16
}

#[unsafe(no_mangle)]
pub fn SpriteTileAllocBitmapOp(bit: u16, op: u8) -> u8 {
    match op {
        0 => {
            free_tile(bit);
            0
        }
        1 => {
            alloc_tile(bit);
            0
        }
        _ => (1u8 << (bit % 8)) & tile_byte(bit),
    }
}

/// Relies on:
///
/// The requests' sources must still hold the images.
#[unsafe(no_mangle)]
pub fn ProcessSpriteCopyRequests() {
    if SHOULD_PROCESS_SPRITE_COPY_REQUESTS.get() == 0 {
        return;
    }

    let mut i = 0usize;
    while SPRITE_COPY_REQUEST_COUNT.get() > 0 && i < MAX_SPRITE_COPY_REQUESTS {
        let request = gl!(SPRITE_COPY_REQUESTS[i]);
        // SAFETY: the caller's.
        {
            cpu_copy16(request.src, request.dest, request.size)
        };
        SPRITE_COPY_REQUEST_COUNT.update(|count| count - 1);
        i += 1;
    }

    SHOULD_PROCESS_SPRITE_COPY_REQUESTS.set(0);
}

fn request_sprite_frame_image_copy(
    index: u16,
    tile_num: u16,
    images: crate::global::View<'_, SpriteFrameImage>,
) {
    let image = images.at(index as usize).get();
    // SAFETY: an image of a `Rom` table, and the sprite\'s tiles in VRAM.
    unsafe {
        RequestSpriteCopy(
            crate::global::Rom::new(image.data.ptr().cast()),
            {
                crate::global::Link::new(
                    (OBJ_VRAM0 + TILE_SIZE_4BPP as usize * tile_num as usize) as *mut u8,
                )
            },
            image.size,
        )
    };
}

/// Asks for a copy in the next vblank.
///
/// Relies on:
///
/// `src` and `dest` must stay valid for `size` bytes until then.
#[unsafe(no_mangle)]
pub fn RequestSpriteCopy(src: crate::global::Rom<u8>, dest: crate::global::Link<u8>, size: u16) {
    let count = SPRITE_COPY_REQUEST_COUNT.get() as usize;
    if count >= MAX_SPRITE_COPY_REQUESTS {
        return;
    }
    gl!(SPRITE_COPY_REQUESTS[count] = SpriteCopyRequest {
        src,
        dest: dest.cast(),
        size
    });
    compiler_fence(Ordering::SeqCst);
    SPRITE_COPY_REQUEST_COUNT.set(count as u8 + 1);
}

const SPRITES_BYTES: usize = size_of::<Sprite>() * MAX_SPRITES;

/// Relies on:
///
/// `dest` must be valid for writing the sprites.
#[unsafe(no_mangle)]
pub fn CopyFromSprites(dest: crate::global::Loan<'_, u8>) {
    // SAFETY: the caller's.
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(gSprites.as_ptr().cast(), dest.ptr(), SPRITES_BYTES)
        }
    };
}

/// Relies on:
///
/// `src` must hold what `CopyFromSprites` stored.
#[unsafe(no_mangle)]
pub fn CopyToSprites(src: crate::global::View<'_, u8>) {
    // SAFETY: the caller's.
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(src.as_ptr(), gSprites.as_ptr().cast(), SPRITES_BYTES)
        }
    };
}

#[unsafe(no_mangle)]
pub fn FreeSpriteTiles(sprite: &crate::global::Global<Sprite>) {
    let tile_tag = gl!(sprite.template).get().tileTag;
    if tile_tag != TAG_NONE {
        FreeSpriteTilesByTag(tile_tag);
    }
}

#[unsafe(no_mangle)]
pub fn FreeSpritePalette(sprite: &crate::global::Global<Sprite>) {
    FreeSpritePaletteByTag(gl!(sprite.template).get().paletteTag);
}

#[unsafe(no_mangle)]
pub fn FreeSpriteOamMatrix(sprite: &crate::global::Global<Sprite>) {
    if is_affine(sprite) {
        FreeOamMatrix(gl!(sprite.oam.matrixNum()) as u8);
        gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
    }
}

#[unsafe(no_mangle)]
pub fn DestroySpriteAndFreeResources(sprite: &crate::global::Global<Sprite>) {
    FreeSpriteTiles(sprite);
    FreeSpritePalette(sprite);
    FreeSpriteOamMatrix(sprite);
    DestroySprite(sprite);
}

#[unsafe(no_mangle)]
pub fn AnimateSprite(sprite: &crate::global::Global<Sprite>) {
    if gl!(sprite.animBeginning()) != 0 {
        begin_anim(sprite);
    } else {
        continue_anim(sprite);
    }

    if gAffineAnimsDisabled.get() != 0 {
        return;
    }

    if gl!(sprite.affineAnimBeginning()) != 0 {
        begin_affine_anim(sprite);
    } else {
        continue_affine_anim(sprite);
    }
}

/// `sprite->anims[animNum]`
fn anim_of(sprite: &crate::global::Global<Sprite>) -> Rom<AnimWord> {
    gl!(sprite.anims).at(gl!(sprite.animNum) as usize).get()
}

/// A command of an animation: `union AnimCmd` read as the frame it may be.
/// The low half is the image, or the type of a command that isn't one.
#[derive(Clone, Copy)]
struct Cmd(u32);

const ANIM_DURATION_SHIFT: u32 = 16;
const ANIM_DURATION_MASK: u32 = 0x003f_0000;
const ANIM_H_FLIP: u32 = 0x0040_0000;
const ANIM_V_FLIP: u32 = 0x0080_0000;

impl Cmd {
    fn image_value(self) -> i16 {
        self.0 as u16 as i16
    }
    /// Also the target of a jump and the count of a loop.
    fn duration(self) -> u8 {
        ((self.0 & ANIM_DURATION_MASK) >> ANIM_DURATION_SHIFT) as u8
    }
    fn h_flip(self) -> u8 {
        u8::from(self.0 & ANIM_H_FLIP != 0)
    }
    fn v_flip(self) -> u8 {
        u8::from(self.0 & ANIM_V_FLIP != 0)
    }
}

/// `sprite->anims[animNum][index]`
fn anim_cmd_at(sprite: &crate::global::Global<Sprite>, index: isize) -> Cmd {
    Cmd(anim_of(sprite).cast::<u32>().offset(index).get())
}

/// `sprite->anims[animNum][animCmdIndex]`
fn anim_cmd(sprite: &crate::global::Global<Sprite>) -> Cmd {
    anim_cmd_at(sprite, gl!(sprite.animCmdIndex) as isize)
}

/// Applies one animation frame: sets the delay, the flip bits and either the
/// sheet tile or a pending image copy.
fn apply_anim_frame(sprite: &crate::global::Global<Sprite>, cmd: Cmd) {
    gl!(sprite.set_animDelayCounter(cmd.duration().saturating_sub(1)));

    if !is_affine(sprite) {
        SetSpriteOamFlipBits(sprite, cmd.h_flip(), cmd.v_flip());
    }

    let image = cmd.image_value() as u16;
    if gl!(sprite.usingSheet()) != 0 {
        gl!(sprite
            .oam
            .set_tileNum(gl!(sprite.sheetTileStart).wrapping_add(image)));
    } else {
        request_sprite_frame_image_copy(image, gl!(sprite.oam.tileNum()), gl!(sprite.images));
    }
}

fn begin_anim(sprite: &crate::global::Global<Sprite>) {
    gl!(sprite.animCmdIndex = 0);
    gl!(sprite.set_animEnded(0));
    gl!(sprite.animLoopCounter = 0);

    let cmd = anim_cmd(sprite);
    if cmd.image_value() != ANIM_END {
        gl!(sprite.set_animBeginning(0));
        apply_anim_frame(sprite, cmd);
    }
}

fn continue_anim(sprite: &crate::global::Global<Sprite>) {
    if gl!(sprite.animDelayCounter()) != 0 {
        if gl!(sprite.animPaused()) == 0 {
            gl!(sprite.set_animDelayCounter(gl!(sprite.animDelayCounter()) - 1));
        }
        if !is_affine(sprite) {
            let cmd = anim_cmd(sprite);
            SetSpriteOamFlipBits(sprite, cmd.h_flip(), cmd.v_flip());
        }
        return;
    }

    if gl!(sprite.animPaused()) != 0 {
        return;
    }

    gl!(sprite.animCmdIndex = gl!(sprite.animCmdIndex).wrapping_add(1));

    let cmd = anim_cmd(sprite);
    match cmd.image_value() {
        ANIM_LOOP => anim_cmd_loop(sprite),
        ANIM_JUMP => {
            gl!(sprite.animCmdIndex = cmd.duration());
            apply_anim_frame(sprite, anim_cmd(sprite));
        }
        ANIM_END => {
            gl!(sprite.animCmdIndex = gl!(sprite.animCmdIndex).wrapping_sub(1));
            gl!(sprite.set_animEnded(1));
        }
        _ => apply_anim_frame(sprite, cmd),
    }
}

fn anim_cmd_loop(sprite: &crate::global::Global<Sprite>) {
    if gl!(sprite.animLoopCounter) != 0 {
        gl!(sprite.animLoopCounter = gl!(sprite.animLoopCounter) - 1);
    } else {
        gl!(sprite.animLoopCounter = anim_cmd(sprite).duration());
    }
    jump_to_top_of_anim_loop(sprite);
    continue_anim(sprite);
}

/// Walks back to the command after the previous loop marker.
fn jump_to_top_of_anim_loop(sprite: &crate::global::Global<Sprite>) {
    if gl!(sprite.animLoopCounter) == 0 {
        return;
    }

    let mut index = gl!(sprite.animCmdIndex).wrapping_sub(1);
    while anim_cmd_at(sprite, index as isize - 1).image_value() != ANIM_LOOP && index != 0 {
        index -= 1;
    }
    gl!(sprite.animCmdIndex = index.wrapping_sub(1));
}

// --------------------------------------------------------- affine anims

/// Command `index` of the running affine animation, as the frame it may be.
/// `xScale` is the type of a command that isn't one, `yScale` its count or
/// target.
fn affine_cmd_at(
    sprite: &crate::global::Global<Sprite>,
    matrix_num: u8,
    index: isize,
) -> AffineAnimFrameCmd {
    let anim_num = gl!((affine_state(matrix_num)).animNum) as usize;
    let anim = gl!(sprite.affineAnims).at(anim_num).get();
    anim.cast::<AffineAnimFrameCmd>().offset(index).get()
}

fn affine_cmd(sprite: &crate::global::Global<Sprite>, matrix_num: u8) -> AffineAnimFrameCmd {
    let index = gl!((affine_state(matrix_num)).animCmdIndex);
    affine_cmd_at(sprite, matrix_num, index as isize)
}

const NO_FRAME: AffineAnimFrameCmd = AffineAnimFrameCmd {
    xScale: 0,
    yScale: 0,
    rotation: 0,
    duration: 0,
};

fn begin_affine_anim(sprite: &crate::global::Global<Sprite>) {
    if !is_affine(sprite) {
        return;
    }

    let first = gl!(sprite.affineAnims).get().cast::<i16>().get();
    if first == AFFINE_ANIM_END {
        return;
    }

    let matrix_num = GetSpriteMatrixNum(sprite);
    affine_anim_state_restart(matrix_num);
    let frame = affine_cmd(sprite, matrix_num);
    gl!(sprite.set_affineAnimBeginning(0));
    gl!(sprite.set_affineAnimEnded(0));
    apply_affine_anim_frame(matrix_num, frame);

    if gl!(sprite.anchored()) != 0 {
        update_sprite_matrix_anchor_pos(sprite);
    }
}

fn continue_affine_anim(sprite: &crate::global::Global<Sprite>) {
    if !is_affine(sprite) {
        return;
    }

    let matrix_num = GetSpriteMatrixNum(sprite);
    let state = affine_state(matrix_num);
    let paused = gl!(sprite.affineAnimPaused()) != 0;

    if gl!(state.delayCounter) != 0 {
        if !paused {
            gl!(state.delayCounter = gl!(state.delayCounter) - 1);
            apply_affine_anim_frame_relative(matrix_num, affine_cmd(sprite, matrix_num));
        }
    } else if paused {
        return;
    } else {
        gl!(state.animCmdIndex = gl!(state.animCmdIndex).wrapping_add(1));
        let cmd = affine_cmd(sprite, matrix_num);
        match cmd.xScale {
            AFFINE_ANIM_LOOP => affine_anim_cmd_loop(matrix_num, sprite, cmd.yScale as u8),
            AFFINE_ANIM_JUMP => {
                gl!(state.animCmdIndex = cmd.yScale as u8);
                apply_affine_anim_frame(matrix_num, affine_cmd(sprite, matrix_num));
            }
            AFFINE_ANIM_END => {
                gl!(sprite.set_affineAnimEnded(1));
                gl!(state.animCmdIndex = gl!(state.animCmdIndex).wrapping_sub(1));
                apply_affine_anim_frame_relative(matrix_num, NO_FRAME);
            }
            _ => apply_affine_anim_frame(matrix_num, cmd),
        }
    }

    if gl!(sprite.anchored()) != 0 {
        update_sprite_matrix_anchor_pos(sprite);
    }
}

fn affine_anim_cmd_loop(matrix_num: u8, sprite: &crate::global::Global<Sprite>, count: u8) {
    let state = affine_state(matrix_num);
    if gl!(state.loopCounter) != 0 {
        gl!(state.loopCounter = gl!(state.loopCounter) - 1);
    } else {
        gl!(state.loopCounter = count);
    }
    jump_to_top_of_affine_anim_loop(matrix_num, sprite);
    continue_affine_anim(sprite);
}

fn jump_to_top_of_affine_anim_loop(matrix_num: u8, sprite: &crate::global::Global<Sprite>) {
    let state = affine_state(matrix_num);
    if gl!(state.loopCounter) == 0 {
        return;
    }

    let mut index = gl!(state.animCmdIndex).wrapping_sub(1);
    while affine_cmd_at(sprite, matrix_num, index as isize - 1).xScale != AFFINE_ANIM_LOOP
        && index != 0
    {
        index -= 1;
    }
    gl!(state.animCmdIndex = index.wrapping_sub(1));
}

/// Applies a frame and sets the delay: the frame's duration, one lower when
/// it isn't zero (the original decrements it in the caller's struct).
fn apply_affine_anim_frame(matrix_num: u8, frame: AffineAnimFrameCmd) {
    let state = affine_state(matrix_num);
    if frame.duration != 0 {
        apply_affine_anim_frame_relative(matrix_num, frame);
        gl!(state.delayCounter = frame.duration - 1);
    } else {
        // A zero duration sets the scale and rotation outright.
        gl!(state.xScale = frame.xScale);
        gl!(state.yScale = frame.yScale);
        gl!(state.rotation = u16::from(frame.rotation) << 8);
        apply_affine_anim_frame_relative(matrix_num, NO_FRAME);
        gl!(state.delayCounter = 0);
    }
}

fn apply_affine_anim_frame_relative(matrix_num: u8, frame: AffineAnimFrameCmd) {
    let state = affine_state(matrix_num);

    let x_scale = gl!(state.xScale).wrapping_add(frame.xScale);
    let y_scale = gl!(state.yScale).wrapping_add(frame.yScale);
    // The low byte of the rotation is always cleared.
    let rotation = gl!(state.rotation).wrapping_add(u16::from(frame.rotation) << 8) & !0xff;

    gl!(state.xScale = x_scale);
    gl!(state.yScale = y_scale);
    gl!(state.rotation = rotation);

    SetOamMatrixRotationScaling(matrix_num, x_scale, y_scale, rotation);
}

#[unsafe(no_mangle)]
pub fn ConvertScaleParam(scale: i16) -> i16 {
    // The original divides without a guard, which traps on some emulators.
    if scale == 0 {
        return 0;
    }
    (0x10000i32 / i32::from(scale)) as i16
}

#[unsafe(no_mangle)]
pub fn GetSpriteMatrixNum(sprite: &crate::global::Global<Sprite>) -> u8 {
    if is_affine(sprite) {
        gl!(sprite.oam.matrixNum()) as u8
    } else {
        0
    }
}

/// Shifts a sprite as it scales so a chosen edge stays put. Only the minigame
/// countdown uses it, so the digits do not slide while they squash.
#[unsafe(no_mangle)]
pub fn SetSpriteMatrixAnchor(sprite: &crate::global::Global<Sprite>, x: i16, y: i16) {
    gl!(sprite.data[ANCHOR_X_SLOT] = x);
    gl!(sprite.data[ANCHOR_Y_SLOT] = y);
    gl!(sprite.set_anchored(1));
}

fn anchor_coord(a0: i32, a1: i32, coord: i32) -> i32 {
    let sub_result = a1 - a0;
    let var1 = if sub_result < 0 {
        -(sub_result) >> 9
    } else {
        -(sub_result >> 9)
    };
    if a0 == 0 {
        return coord - var1;
    }
    coord - (((coord.wrapping_mul(a1)) as u32 / a0 as u32) as i32 + var1)
}

fn update_sprite_matrix_anchor_pos(sprite: &crate::global::Global<Sprite>) {
    let x = i32::from(gl!(sprite.data[ANCHOR_X_SLOT]));
    let y = i32::from(gl!(sprite.data[ANCHOR_Y_SLOT]));
    let oam = gl!(sprite.oam);
    let m = matrix(oam.matrixNum() as u8);
    let dimensions = OAM_DIMENSIONS[oam.shape().min(2) as usize][oam.size() as usize & 3];

    let shifted = |dimension: u8, scale: i16, coord: i32| {
        let dimension = i32::from(dimension);
        let scaled = if scale == 0 {
            0
        } else {
            (dimension << 16) / i32::from(scale)
        };
        anchor_coord(dimension << 8, scaled, coord) as i16
    };
    if x != NO_ANCHOR {
        gl!(sprite.x2 = shifted(dimensions[0], m[0], x));
    }
    if y != NO_ANCHOR {
        gl!(sprite.y2 = shifted(dimensions[1], m[3], y));
    }
}

/// Bits 3 and 4 of `matrixNum` double as the flip flags when the sprite is
/// not affine.
#[unsafe(no_mangle)]
pub fn SetSpriteOamFlipBits(sprite: &crate::global::Global<Sprite>, h_flip: u8, v_flip: u8) {
    let h = (u32::from(h_flip) ^ u32::from(gl!(sprite.hFlip()))) & 1;
    let v = (u32::from(v_flip) ^ u32::from(gl!(sprite.vFlip()))) & 1;
    let value = (gl!(sprite.oam.matrixNum()) & 0x7) | (h << 3) | (v << 4);
    gl!(sprite.oam.set_matrixNum(value));
}

fn affine_anim_state_restart(matrix_num: u8) {
    let state = affine_state(matrix_num);
    gl!(state.animCmdIndex = 0);
    gl!(state.delayCounter = 0);
    gl!(state.loopCounter = 0);
}

fn affine_anim_state_start(matrix_num: u8, anim_num: u8) {
    let state = affine_state(matrix_num);
    gl!(state.animNum = anim_num);
    affine_anim_state_restart(matrix_num);
    gl!(state.xScale = 0x0100);
    gl!(state.yScale = 0x0100);
    gl!(state.rotation = 0);
}

#[unsafe(no_mangle)]
pub fn AffineAnimStateReset(matrix_num: u8) {
    affine_anim_state_start(matrix_num, 0);
}

#[unsafe(no_mangle)]
pub fn StartSpriteAnim(sprite: &crate::global::Global<Sprite>, anim_num: u8) {
    gl!(sprite.animNum = anim_num);
    gl!(sprite.set_animBeginning(1));
    gl!(sprite.set_animEnded(0));
}

#[unsafe(no_mangle)]
pub fn StartSpriteAnimIfDifferent(sprite: &crate::global::Global<Sprite>, anim_num: u8) {
    if gl!(sprite.animNum) != anim_num {
        StartSpriteAnim(sprite, anim_num);
    }
}

#[unsafe(no_mangle)]
pub fn SeekSpriteAnim(sprite: &crate::global::Global<Sprite>, anim_cmd_index: u8) {
    let paused = gl!(sprite.animPaused());
    gl!(sprite.animCmdIndex = anim_cmd_index.wrapping_sub(1));
    gl!(sprite.set_animDelayCounter(0));
    gl!(sprite.set_animBeginning(0));
    gl!(sprite.set_animEnded(0));
    gl!(sprite.set_animPaused(0));
    continue_anim(sprite);
    let delay = gl!(sprite.animDelayCounter());
    if delay != 0 {
        gl!(sprite.set_animDelayCounter(delay + 1));
    }
    gl!(sprite.set_animPaused(paused));
}

#[unsafe(no_mangle)]
pub fn StartSpriteAffineAnim(sprite: &crate::global::Global<Sprite>, anim_num: u8) {
    affine_anim_state_start(GetSpriteMatrixNum(sprite), anim_num);
    gl!(sprite.set_affineAnimBeginning(1));
    gl!(sprite.set_affineAnimEnded(0));
}

fn affine_anim_num(sprite: &crate::global::Global<Sprite>) -> u8 {
    gl!((affine_state(GetSpriteMatrixNum(sprite))).animNum)
}

#[unsafe(no_mangle)]
pub fn StartSpriteAffineAnimIfDifferent(sprite: &crate::global::Global<Sprite>, anim_num: u8) {
    if affine_anim_num(sprite) != anim_num {
        StartSpriteAffineAnim(sprite, anim_num);
    }
}

#[unsafe(no_mangle)]
pub fn ChangeSpriteAffineAnim(sprite: &crate::global::Global<Sprite>, anim_num: u8) {
    gl!((affine_state(GetSpriteMatrixNum(sprite))).animNum = anim_num);
    gl!(sprite.set_affineAnimBeginning(1));
    gl!(sprite.set_affineAnimEnded(0));
}

#[unsafe(no_mangle)]
pub fn ChangeSpriteAffineAnimIfDifferent(sprite: &crate::global::Global<Sprite>, anim_num: u8) {
    if affine_anim_num(sprite) != anim_num {
        ChangeSpriteAffineAnim(sprite, anim_num);
    }
}

#[unsafe(no_mangle)]
pub fn SetSpriteSheetFrameTileNum(sprite: &crate::global::Global<Sprite>) {
    if gl!(sprite.usingSheet()) == 0 {
        return;
    }
    let tile_offset = anim_cmd(sprite).image_value().max(0) as u16;
    gl!(sprite
        .oam
        .set_tileNum(gl!(sprite.sheetTileStart).wrapping_add(tile_offset)));
}

#[unsafe(no_mangle)]
pub fn ResetAffineAnimData() {
    gAffineAnimsDisabled.set(0);
    gOamMatrixAllocBitmap.set(0);
    ResetOamMatrices();
    for i in 0..OAM_MATRIX_COUNT {
        AffineAnimStateReset(i as u8);
    }
}

#[unsafe(no_mangle)]
pub fn AllocOamMatrix() -> u8 {
    let bitmap = gOamMatrixAllocBitmap.get();
    match (0..OAM_MATRIX_COUNT).find(|i| bitmap & (1 << i) == 0) {
        Some(i) => {
            gOamMatrixAllocBitmap.set(bitmap | (1 << i));
            i as u8
        }
        None => 0xff,
    }
}

#[unsafe(no_mangle)]
pub fn FreeOamMatrix(matrix_num: u8) {
    let bit = 1u32.checked_shl(matrix_num.into()).unwrap_or(0);
    gOamMatrixAllocBitmap.update(|bitmap| bitmap & !bit);
    SetOamMatrix(matrix_num, 0x100, 0, 0, 0x100);
}

#[unsafe(no_mangle)]
pub fn InitSpriteAffineAnim(sprite: &crate::global::Global<Sprite>) {
    let matrix_num = AllocOamMatrix();
    if matrix_num == 0xff {
        return;
    }

    calc_center_to_corner_vec(sprite);
    gl!(sprite.oam.set_matrixNum(u32::from(matrix_num)));
    gl!(sprite.set_affineAnimBeginning(1));
    AffineAnimStateReset(matrix_num);
}

#[unsafe(no_mangle)]
pub fn SetOamMatrixRotationScaling(matrix_num: u8, x_scale: i16, y_scale: i16, rotation: u16) {
    let m = obj_affine_set(
        ConvertScaleParam(x_scale),
        ConvertScaleParam(y_scale),
        rotation,
    );
    set_matrix(matrix_num, [m.a, m.b, m.c, m.d]);
}

/// Relies on:
///
/// `sheet` must point to a sheet whose data is as long as it says.
#[unsafe(no_mangle)]
pub fn LoadSpriteSheet(sheet: crate::global::View<'_, SpriteSheet>) -> u16 {
    // SAFETY: the caller's.
    let SpriteSheet { data, size, tag } = { *sheet };
    let tile_start = AllocSpriteTiles(size / TILE_SIZE_4BPP);
    if tile_start < 0 {
        return 0;
    }

    AllocSpriteTileRange(tag, tile_start as u16, size / TILE_SIZE_4BPP);
    let dest = OBJ_VRAM0 + TILE_SIZE_4BPP as usize * tile_start as usize;
    // SAFETY: the caller's; the tiles were allocated in VRAM.
    {
        cpu_copy16(
            data.rom().cast(),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(dest as *mut u8)
            },
            size,
        )
    };
    tile_start as u16
}

/// Relies on:
///
/// As `LoadSpriteSheet`, for an array that ends with a null `data`.
#[unsafe(no_mangle)]
pub fn LoadSpriteSheets(mut sheets: crate::global::View<'_, SpriteSheet>) {
    // SAFETY: the caller's.
    {
        while !(*sheets).data.is_null() {
            LoadSpriteSheet(sheets);
            sheets = sheets.at(1);
        }
    }
}

#[unsafe(no_mangle)]
pub fn FreeSpriteTilesByTag(tag: u16) {
    let index = IndexOfSpriteTileTag(tag) as usize;
    if index == 0xff {
        return;
    }

    let [start, count] = gl!(SPRITE_TILE_RANGES[index]);
    for i in start..start + count {
        free_tile(i);
    }
    gl!(SPRITE_TILE_RANGE_TAGS[index] = TAG_NONE);
}

#[unsafe(no_mangle)]
pub fn FreeSpriteTileRanges() {
    SPRITE_TILE_RANGE_TAGS.set(CArray([TAG_NONE; MAX_SPRITES]));
    SPRITE_TILE_RANGES.set(CArray([[0; 2]; MAX_SPRITES]));
}

#[unsafe(no_mangle)]
pub fn GetSpriteTileStartByTag(tag: u16) -> u16 {
    let index = IndexOfSpriteTileTag(tag) as usize;
    if index == 0xff {
        return 0xffff;
    }
    gl!(SPRITE_TILE_RANGES[index])[0]
}

#[unsafe(no_mangle)]
pub fn IndexOfSpriteTileTag(tag: u16) -> u8 {
    (0..MAX_SPRITES)
        .find(|&i| gl!(SPRITE_TILE_RANGE_TAGS[i]) == tag)
        .map_or(0xff, |i| i as u8)
}

#[unsafe(no_mangle)]
pub fn GetSpriteTileTagByTileStart(start: u16) -> u16 {
    for i in 0..MAX_SPRITES {
        let tag = gl!(SPRITE_TILE_RANGE_TAGS[i]);
        if tag != TAG_NONE && gl!(SPRITE_TILE_RANGES[i])[0] == start {
            return tag;
        }
    }
    TAG_NONE
}

#[unsafe(no_mangle)]
pub fn AllocSpriteTileRange(tag: u16, start: u16, count: u16) {
    // With all 64 ranges taken C writes past the arrays.
    let free_index = IndexOfSpriteTileTag(TAG_NONE) as usize;
    if free_index < MAX_SPRITES {
        gl!(SPRITE_TILE_RANGE_TAGS[free_index] = tag);
        gl!(SPRITE_TILE_RANGES[free_index] = [start, count]);
    }
}

#[unsafe(no_mangle)]
pub fn FreeAllSpritePalettes() {
    gReservedSpritePaletteCount.set(0);
    SPRITE_PALETTE_TAGS.set(CArray([TAG_NONE; 16]));
}

/// Relies on:
///
/// `palette` must point to a palette with sixteen colours.
#[unsafe(no_mangle)]
pub fn LoadSpritePalette(palette: crate::global::View<'_, SpritePalette>) -> u8 {
    // SAFETY: the caller's.
    let SpritePalette { data, tag } = { *palette };
    let index = IndexOfSpritePaletteTag(tag);
    if index != 0xff {
        return index;
    }

    let index = AllocSpritePalette(tag);
    if index != 0xff {
        // PLTT_ID: sixteen colours per slot.
        crate::palette::LoadPalette(
            data.cast(),
            OBJ_PLTT_OFFSET + u16::from(index) * 16,
            PLTT_SIZE_4BPP,
        );
    }
    index
}

/// Relies on:
///
/// As `LoadSpritePalette`, for an array that ends with a null `data`.
#[unsafe(no_mangle)]
pub fn LoadSpritePalettes(mut palettes: crate::global::View<'_, SpritePalette>) {
    // SAFETY: the caller's.
    {
        while !(*palettes).data.is_null() && LoadSpritePalette(palettes) != 0xff {
            palettes = palettes.at(1);
        }
    }
}

#[unsafe(no_mangle)]
pub fn AllocSpritePalette(tag: u16) -> u8 {
    let index = IndexOfSpritePaletteTag(TAG_NONE);
    if index != 0xff {
        gl!(SPRITE_PALETTE_TAGS[index as usize] = tag);
    }
    index
}

#[unsafe(no_mangle)]
pub fn IndexOfSpritePaletteTag(tag: u16) -> u8 {
    (gReservedSpritePaletteCount.get() as usize..16)
        .find(|&i| gl!(SPRITE_PALETTE_TAGS[i]) == tag)
        .map_or(0xff, |i| i as u8)
}

#[unsafe(no_mangle)]
pub fn GetSpritePaletteTagByPaletteNum(palette_num: u8) -> u16 {
    let i = palette_num as usize;
    if i < 16 {
        gl!(SPRITE_PALETTE_TAGS[i])
    } else {
        TAG_NONE
    }
}

#[unsafe(no_mangle)]
pub fn FreeSpritePaletteByTag(tag: u16) {
    let index = IndexOfSpritePaletteTag(tag);
    if index != 0xff {
        gl!(SPRITE_PALETTE_TAGS[index as usize] = TAG_NONE);
    }
}

#[unsafe(no_mangle)]
pub fn SetSubspriteTables(sprite: Ref<Sprite>, tables: Rom<SubspriteTable>) {
    gl!(sprite.subspriteTables = tables);
    gl!(sprite.set_subspriteTableNum(0));
    gl!(sprite.set_subspriteMode(SUBSPRITES_ON));
}

/// Adds the sprite at `*oam_index`, and moves that on; 1 if the buffer is full.
#[unsafe(no_mangle)]
pub fn AddSpriteToOamBuffer(sprite: &crate::global::Global<Sprite>, oam_index: &mut u8) -> u8 {
    if *oam_index >= gOamLimit.get() {
        return 1;
    }

    if gl!(sprite.subspriteTables).is_null() || gl!(sprite.subspriteMode()) == SUBSPRITES_OFF {
        put_oam(oam_index, gl!(sprite.oam));
        return 0;
    }

    add_subsprites_to_oam_buffer(sprite, oam_index)
}

fn put_oam(oam_index: &mut u8, oam: crate::types::OamData) {
    let i = *oam_index as usize;
    if i < 128 {
        gl!(@at crate::agb_main::gMain; .oamBuffer[i] = oam);
    }
    *oam_index += 1;
}

fn add_subsprites_to_oam_buffer(sprite: &crate::global::Global<Sprite>, oam_index: &mut u8) -> u8 {
    let limit = gOamLimit.get();
    let table = gl!(sprite.subspriteTables)
        .at(gl!(sprite.subspriteTableNum()) as usize)
        .get();
    let oam = gl!(sprite.oam);

    if table.subsprites.is_null() {
        put_oam(oam_index, oam);
        return 0;
    }

    let h_flip = (oam.matrixNum() >> 3) & 1;
    let v_flip = (oam.matrixNum() >> 4) & 1;
    let base_x = (oam.x() as u16).wrapping_sub(gl!(sprite.centerToCornerVecX) as u16);
    let base_y = (oam.y() as u16).wrapping_sub(gl!(sprite.centerToCornerVecY) as u16);

    for i in 0..table.subspriteCount as usize {
        if *oam_index >= limit {
            return 1;
        }

        let subsprite = table.subsprites.at(i).get();
        let dimensions =
            OAM_DIMENSIONS[subsprite.shape().min(2) as usize][subsprite.size() as usize & 3];

        // A flipped subsprite is mirrored about its own far edge.
        let mut x = i16::from(subsprite.x);
        let mut y = i16::from(subsprite.y);
        if h_flip != 0 {
            x = -(x + i16::from(dimensions[0]));
        }
        if v_flip != 0 {
            y = -(y + i16::from(dimensions[1]));
        }

        let mut entry = oam;
        entry.set_shape(subsprite.shape().into());
        entry.set_size(subsprite.size().into());
        entry.set_x(base_x.wrapping_add(x as u16).into());
        entry.set_y(base_y.wrapping_add(y as u16).into());
        entry.set_tileNum(oam.tileNum().wrapping_add(subsprite.tileOffset()));
        if gl!(sprite.subspriteMode()) != SUBSPRITES_IGNORE_PRIORITY {
            entry.set_priority(subsprite.priority());
        }
        put_oam(oam_index, entry);
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bios_and_dma_structures_are_word_aligned() {
        assert_eq!(align_of::<ObjAffineSource>(), 4);
        assert_eq!(size_of::<ObjAffineSource>(), 8);
        assert_eq!(align_of::<OamMatrix>(), 4);
        assert_eq!(size_of::<OamMatrix>(), 8);
        assert_eq!(align_of::<AffineAnimState>(), 4);
        assert_eq!(size_of::<AffineAnimState>(), 12);
    }

    #[test]
    fn sprites_are_created_drawn_and_destroyed() {
        ResetSpriteData();
        let id = CreateSprite(DUMMY_TEMPLATE, 100, 50, 3);
        assert_eq!(id, 0);
        let sprite = gl!(&gSprites[0]);
        assert_eq!(
            (gl!(sprite.x), gl!(sprite.y), gl!(sprite.subpriority)),
            (100, 50, 3)
        );
        BuildOamBuffer();
        let first = gl!(@at crate::agb_main::gMain; .oamBuffer[0]);
        // an 8x8 sprite: its corner is 4 pixels up and left of its centre
        assert_eq!((first.x(), first.y()), (96, 46));
        // the rest is parked
        assert_eq!(gl!(@at crate::agb_main::gMain; .oamBuffer[1]).y(), 160);
        StartSpriteAnim(sprite, 0);
        AnimateSprite(sprite);
        DestroySprite(sprite);
        assert!(!in_use(sprite));

        tiles_are_allocated_in_runs_and_freed();
    }

    /// Part of the test above: they share the tile tables.
    fn tiles_are_allocated_in_runs_and_freed() {
        FreeSpriteTileRanges();
        gReservedSpriteTileCount.set(0);
        AllocSpriteTiles(0);
        assert_eq!(AllocSpriteTiles(4), 0);
        assert_eq!(AllocSpriteTiles(8), 4);
        AllocSpriteTileRange(7, 4, 8);
        assert_eq!(GetSpriteTileStartByTag(7), 4);
        FreeSpriteTilesByTag(7);
        assert_eq!(AllocSpriteTiles(8), 4);
        assert_eq!(AllocSpriteTiles(1024), -1);
        // no such tile
        free_tile(5000);
        AllocSpriteTiles(0);
    }

    #[test]
    fn the_dummy_oam_entry_parks_the_sprite_off_screen() {
        let attr0 = u16::from_le_bytes([gDummyOamData.0[0], gDummyOamData.0[1]]);
        let attr1 = u16::from_le_bytes([gDummyOamData.0[2], gDummyOamData.0[3]]);
        let attr2 = u16::from_le_bytes([gDummyOamData.0[4], gDummyOamData.0[5]]);
        assert_eq!(attr0 & 0xff, DISPLAY_HEIGHT as u16);
        assert_eq!(attr1 & 0x1ff, (DISPLAY_WIDTH + 64) as u16);
        // Lowest priority.
        assert_eq!((attr2 >> 10) & 0x3, 3);
    }

    #[test]
    fn center_to_corner_vectors_are_the_negated_half_dimensions() {
        for shape in 0..3 {
            for size in 0..4 {
                let vec = CENTER_TO_CORNER_VEC_TABLE[shape][size];
                let dim = OAM_DIMENSIONS[shape][size];
                assert_eq!(vec[0] as i8, -(dim[0] as i8) / 2);
                assert_eq!(vec[1] as i8, -(dim[1] as i8) / 2);
            }
        }
    }

    #[test]
    fn doubling_a_center_to_corner_vector_wraps_in_a_u8() {
        // -32 doubled is -64, which is what the u8 wraparound produces.
        assert_eq!(0xe0u8.wrapping_mul(2) as i8, -64);
        assert_eq!(0xfcu8.wrapping_mul(2) as i8, -8);
    }

    #[test]
    fn anim_command_fields_sit_where_the_bitfields_put_them() {
        // imageValue 5, duration 3, hFlip set.
        let cmd = Cmd(5u32 | (3 << ANIM_DURATION_SHIFT) | ANIM_H_FLIP);
        assert_eq!(cmd.image_value(), 5);
        assert_eq!(cmd.duration(), 3);
        assert_eq!(cmd.h_flip(), 1);
        assert_eq!(cmd.v_flip(), 0);
        // ANIM_END is all ones in the low half.
        assert_eq!(Cmd(0x0000_ffff).image_value(), ANIM_END);
    }

    #[test]
    fn scale_conversion_inverts_the_fixed_point_scale() {
        // 0x100 is 1.0 in 8.8, so its reciprocal is itself.
        assert_eq!({ ConvertScaleParam(0x100) }, 0x100);
        assert_eq!({ ConvertScaleParam(0x200) }, 0x80);
        // The original divides unguarded; zero is trapped here instead.
        assert_eq!({ ConvertScaleParam(0) }, 0);
    }
}
