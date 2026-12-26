//! LZ77 decompression helpers (the BIOS does the work) and the Pokémon
//! picture loaders that pick Unown forms, the "?" picture and Deoxys' forms.

use crate::ffi::{Align4, CompressedSpritePalette, CompressedSpriteSheet, CpuSet};
use crate::malloc::{AllocZeroed, Free};
use crate::sprite::{LoadSpritePalette, LoadSpriteSheet};

const NUM_SPECIES: i32 = 0x19c;
const SPECIES_UNOWN: i32 = 0xc9;
const SPECIES_UNOWN_B: u16 = 0x19d;
const SPECIES_DEOXYS: i32 = 0x19a;
const NUM_UNOWN_FORMS: u32 = 28;
const MON_PIC_SIZE: u32 = 0x800;
const SHEET_SIZE: usize = 8;

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gDecompressionBuffer: crate::global::Global<Align4<[u8; 0x4000]>> =
    crate::global::Global::new(Align4([0; 0x4000]));

/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::View<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    // SAFETY: what a `Rom` and a `Link` promise; the data says how long it is.
    crate::c::LZ77UnCompWram(a0.cast(), a1.cast());
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::View<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    {
        crate::c::LZ77UnCompVram(a0.cast(), a1.cast());
    }
}
/// `DrawSpindaSpots` with this module's view of its types.
#[inline]
fn DrawSpindaSpots(a0: u16, a1: u32, a2: crate::global::Loan<'_, u8>, a3: u8) {
    {
        crate::pokemon::DrawSpindaSpots(a0, a1, a2 as _, a3);
    }
}

/// `struct SpriteSheet { const void *data; u16 size; u16 tag; }`
#[repr(C, align(4))]
struct SpriteSheet {
    data: crate::global::Rom<u8>,
    size: u16,
    tag: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SpriteSheet {}

/// `struct SpritePalette { const u16 *data; u16 tag; }`
#[repr(C, align(4))]
struct SpritePalette {
    data: crate::global::Rom<u8>,
    tag: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SpritePalette {}

#[inline]
fn buffer() -> crate::global::Link<u8> {
    // SAFETY: a global.
    crate::global::Loan::to(crate::gl!(&gDecompressionBuffer)).cast()
}

#[inline]
fn table_entry(
    table: crate::global::Rom<CompressedSpriteSheet>,
    index: usize,
) -> crate::global::Rom<CompressedSpriteSheet> {
    table.cast::<u8>().wrapping_add(index * SHEET_SIZE).cast()
}

#[unsafe(no_mangle)]
pub fn LZDecompressWram(src: crate::global::View<'_, u32>, dest: crate::global::Loan<'_, u8>) {
    {
        LZ77UnCompWram(src, dest.cast())
    };
}

#[unsafe(no_mangle)]
pub fn LZDecompressVram(src: crate::global::View<'_, u32>, dest: crate::global::Loan<'_, u8>) {
    {
        LZ77UnCompVram(src, dest.cast())
    };
}

fn load_sheet(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    into: crate::global::Link<u8>,
) -> u16 {
    {
        LZ77UnCompWram(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new((*src).data)
            },
            into.cast(),
        )
    };
    let sheet = SpriteSheet {
        data: into.rom(),
        size: { (*src).size },
        tag: { (*src).tag },
    };
    {
        LoadSpriteSheet({
            /* SAFETY: a local, which `unsafe` doesn't keep. */
            {
                /* SAFETY: a local, used only in this function. */
                {
                    /* SAFETY: a local, which `unsafe` doesn't keep. */
                    {
                        /* SAFETY: a local, used only in this function. */
                        unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            crate::global::Rom::new((&raw const sheet).cast())
                        }
                    }
                }
            }
        })
    }
}

fn load_palette(
    src: crate::global::View<'_, CompressedSpritePalette>,
    into: crate::global::Link<u8>,
) {
    {
        LZ77UnCompWram(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new((*src).data)
            },
            into.cast(),
        )
    };
    let palette = SpritePalette {
        data: into.rom(),
        tag: { (*src).tag },
    };
    {
        LoadSpritePalette({
            /* SAFETY: a local, which `LoadSpritePalette` doesn't keep. */
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new((&raw const palette).cast())
            }
        })
    };
}

#[unsafe(no_mangle)]
pub fn LoadCompressedSpriteSheet(src: crate::global::View<'_, CompressedSpriteSheet>) -> u16 {
    load_sheet(src, buffer())
}

#[unsafe(no_mangle)]
pub fn LoadCompressedSpriteSheetOverrideBuffer(
    src: crate::global::Rom<CompressedSpriteSheet>,
    into: crate::global::Link<u8>,
) {
    {
        load_sheet(src, into)
    };
}

#[unsafe(no_mangle)]
pub fn LoadCompressedSpritePalette(src: crate::global::View<'_, CompressedSpritePalette>) {
    {
        load_palette(src, buffer())
    };
}

#[unsafe(no_mangle)]
pub fn LoadCompressedSpritePaletteOverrideBuffer(
    src: crate::global::Rom<CompressedSpritePalette>,
    into: crate::global::Link<u8>,
) {
    {
        load_palette(src, into)
    };
}

fn decompress_pic(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    into: crate::global::Loan<'_, u8>,
    species: i32,
) {
    let src = if species > NUM_SPECIES {
        &raw const (*crate::c::view::<CompressedSpriteSheet, _>(
            &crate::data::data_tables::gMonFrontPicTable,
        ))
    } else {
        src.as_ptr()
    };
    {
        LZ77UnCompWram(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new((*src).data)
            },
            into.cast(),
        )
    };
}

#[unsafe(no_mangle)]
pub fn DecompressPicFromTable(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    into: crate::global::Loan<'_, u8>,
    species: i32,
) {
    {
        decompress_pic(src, into, species)
    };
    {
        duplicate_deoxys_tiles(into, species)
    };
}

#[unsafe(no_mangle)]
pub fn DecompressPicFromTable_2(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    into: crate::global::Loan<'_, u8>,
    species: i32,
) {
    {
        DecompressPicFromTable(src, into, species)
    };
}

#[unsafe(no_mangle)]
pub fn DecompressPicFromTable_DontHandleDeoxys(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    into: crate::global::Loan<'_, u8>,
    species: i32,
) {
    {
        decompress_pic(src, into, species)
    };
}

fn is_front_pic(src: crate::global::View<'_, CompressedSpriteSheet>, species: i32) -> u8 {
    let front = {
        table_entry(
            crate::global::Rom::of(crate::c::view::<CompressedSpriteSheet, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            )),
            species as usize,
        )
    };
    u8::from(core::ptr::eq(src.as_ptr(), front.as_ptr()))
}

/// Decompresses a species' picture, handling Unown's letter forms and the
/// "?" picture for out-of-range species.
fn load_special_pic(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    dest: crate::global::Loan<'_, u8>,
    species: i32,
    personality: u32,
    is_front_pic: u8,
) {
    let src = if species == SPECIES_UNOWN {
        let letter = (((personality & 0x0300_0000) >> 18)
            | ((personality & 0x0003_0000) >> 12)
            | ((personality & 0x0000_0300) >> 6)
            | (personality & 0x0000_0003))
            % NUM_UNOWN_FORMS;
        // Unown A is the base species; the other letters are stored apart.
        let index = if letter == 0 {
            SPECIES_UNOWN as u16
        } else {
            (letter as u16).wrapping_add(SPECIES_UNOWN_B - 1)
        };
        let table = if is_front_pic == 0 {
            &raw const (*crate::c::view::<CompressedSpriteSheet, _>(
                &crate::data::data_tables::gMonBackPicTable,
            ))
        } else {
            &raw const (*crate::c::view::<CompressedSpriteSheet, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            ))
        };
        table_entry(
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(table)
                }
            },
            usize::from(index),
        )
    } else if species > NUM_SPECIES {
        crate::global::Rom::of(crate::c::view::<CompressedSpriteSheet, _>(
            &crate::data::data_tables::gMonFrontPicTable,
        ))
    } else {
        src
    };
    {
        LZ77UnCompWram(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new((*src).data)
            },
            dest.cast(),
        )
    };
}

#[unsafe(no_mangle)]
pub fn LoadSpecialPokePic(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    dest: crate::global::Loan<'_, u8>,
    species: i32,
    personality: u32,
    is_front_pic: u8,
) {
    {
        load_special_pic(src, dest, species, personality, is_front_pic)
    };
    {
        duplicate_deoxys_tiles(dest, species)
    };
    {
        DrawSpindaSpots(species as u16, personality, dest, is_front_pic)
    };
}

#[unsafe(no_mangle)]
pub fn LoadSpecialPokePic_2(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    dest: crate::global::Loan<'_, u8>,
    species: i32,
    personality: u32,
    is_front_pic: u8,
) {
    {
        LoadSpecialPokePic(src, dest, species, personality, is_front_pic)
    };
}

#[unsafe(no_mangle)]
pub fn LoadSpecialPokePic_DontHandleDeoxys(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    dest: crate::global::Loan<'_, u8>,
    species: i32,
    personality: u32,
    is_front_pic: u8,
) {
    {
        load_special_pic(src, dest, species, personality, is_front_pic)
    };
    {
        DrawSpindaSpots(species as u16, personality, dest, is_front_pic)
    };
}

#[unsafe(no_mangle)]
pub fn HandleLoadSpecialPokePic(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    dest: crate::global::Loan<'_, u8>,
    species: i32,
    personality: u32,
) {
    // The _2 variant is what the original calls here.
    {
        LoadSpecialPokePic_2(src, dest, species, personality, is_front_pic(src, species))
    };
}

#[unsafe(no_mangle)]
pub fn HandleLoadSpecialPokePic_2(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    dest: crate::global::Loan<'_, u8>,
    species: i32,
    personality: u32,
) {
    {
        LoadSpecialPokePic_2(src, dest, species, personality, is_front_pic(src, species))
    };
}

#[unsafe(no_mangle)]
pub fn HandleLoadSpecialPokePic_DontHandleDeoxys(
    src: crate::global::View<'_, CompressedSpriteSheet>,
    dest: crate::global::Loan<'_, u8>,
    species: i32,
    personality: u32,
) {
    {
        LoadSpecialPokePic_DontHandleDeoxys(
            src,
            dest,
            species,
            personality,
            is_front_pic(src, species),
        )
    };
}

#[unsafe(no_mangle)]
pub unsafe fn Unused_LZDecompressWramIndirect(
    src: *const *const u32,
    dest: crate::global::Loan<'_, u8>,
) {
    unsafe { LZ77UnCompWram(crate::global::Rom::new(src.read()), dest.cast()) };
}

#[unsafe(no_mangle)]
pub fn GetDecompressedDataSize(ptr: crate::global::View<'_, u32>) -> u32 {
    let bytes = ptr.cast::<u8>();
    {
        (u32::from(bytes.at(3).get()) << 16)
            | (u32::from(bytes.at(2).get()) << 8)
            | u32::from(bytes.at(1).get())
    }
}

#[unsafe(no_mangle)]
pub fn LoadCompressedSpriteSheetUsingHeap(
    src: crate::global::View<'_, CompressedSpriteSheet>,
) -> u8 {
    let size = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (*src).data.read()
        }
    } >> 8;
    let heap = { AllocZeroed(size) };
    {
        load_sheet(src, unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(heap)
        })
    };
    {
        Free(heap)
    };
    0
}

#[unsafe(no_mangle)]
pub fn LoadCompressedSpritePaletteUsingHeap(
    src: crate::global::View<'_, CompressedSpritePalette>,
) -> u8 {
    let size = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (*src).data.read()
        }
    } >> 8;
    let heap = { AllocZeroed(size) };
    {
        load_palette(src, unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(heap)
        })
    };
    {
        Free(heap)
    };
    0
}

/// Deoxys' normal form is the second half of its picture.
fn duplicate_deoxys_tiles(pointer: crate::global::Loan<'_, u8>, species: i32) {
    if species == SPECIES_DEOXYS {
        const CPU_SET_32BIT: u32 = 0x0400_0000;
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                CpuSet(
                    pointer.add(MON_PIC_SIZE as usize).ptr().cast(),
                    pointer.ptr().cast(),
                    CPU_SET_32BIT | (MON_PIC_SIZE / 4),
                )
            }
        };
    }
}
