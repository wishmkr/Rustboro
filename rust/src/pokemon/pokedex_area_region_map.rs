//! The Hoenn map background shown behind the Pokédex area screen.

use crate::bg::{ChangeBgX, ChangeBgY, SetBgAttribute, ShowBg};
use crate::ffi::CpuSet;
use crate::malloc::{Alloc, Free};
use crate::menu::FreeTempTileDataBuffersIfPossible;

const BG_ATTR_PALETTEMODE: u8 = 4;
const BG_ATTR_METRIC: u8 = 8;
const BG_ATTR_TYPE: u8 = 9;
const BG_TYPE_AFFINE: u8 = 1;
const BG_COORD_SET: u8 = 0;
const CPU_SET_32BIT: u32 = 0x0400_0000;
/// `BG_PLTT_ID(7)`
const MAP_PALETTE_INDEX: usize = 7 * 16;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static BG_NUM: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

crate::incbin!(
    sPokedexAreaMap_Pal,
    "../../../build/assets/graphics/pokedex/region_map.pal.gbapal"
);
crate::incbin!(
    sPokedexAreaMap_Gfx,
    "../../../build/assets/graphics/pokedex/region_map.png_num_tiles_232__Wnum_tiles.8bpp.lz"
);
crate::incbin!(
    sPokedexAreaMap_Tilemap,
    "../../../build/assets/graphics/pokedex/region_map.bin.lz"
);
crate::incbin!(
    sPokedexAreaMapAffine_Gfx,
    "../../../build/assets/graphics/pokedex/region_map_affine.png_num_tiles_233__Wnum_tiles.8bpp.lz"
);
crate::incbin!(
    sPokedexAreaMapAffine_Tilemap,
    "../../../build/assets/graphics/pokedex/region_map_affine.bin.lz"
);

/// `DecompressAndCopyTileDataToVram` with this module's view of its types.
#[inline]
fn DecompressAndCopyTileDataToVram(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u32,
    a3: u16,
    a4: u8,
) -> crate::global::Link<u8> {
    crate::menu::DecompressAndCopyTileDataToVram(a0, a1.cast(), a2, a3, a4).cast()
}
/// `AddValToTilemapBuffer` with this module's view of its types.
#[inline]
fn AddValToTilemapBuffer(a0: crate::global::Loan<'_, u8>, a1: i32, a2: i32, a3: i32, a4: u32) {
    {
        crate::menu::AddValToTilemapBuffer(a0.cast(), a1, a2, a3, a4);
    }
}

/// `struct PokedexAreaMapTemplate { u32 bg:2; u32 offset:8; u32 mode:2; ... }`
#[inline]
fn template_fields(bits: u32) -> (u8, u8, u8) {
    (
        (bits & 3) as u8,
        ((bits >> 2) & 0xff) as u8,
        ((bits >> 10) & 3) as u8,
    )
}

#[unsafe(no_mangle)]
pub fn LoadPokedexAreaMapGfx(template: crate::global::View<'_, u32>) {
    let (bg, offset, mode) = template_fields(template.get());
    // The C code allocates sizeof(u8 *) for what it uses as a u8.
    let bg_num = { Alloc(4) };
    {
        crate::global::Loan::to(crate::gl!(&BG_NUM)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(bg_num)
        })
    };

    let (metric, gfx, tilemap, size, affine) = if mode == 0 {
        (
            0,
            sPokedexAreaMap_Gfx.as_ptr(),
            sPokedexAreaMap_Tilemap.as_ptr(),
            32,
            0,
        )
    } else {
        // Never reached: every caller passes mode 0.
        (
            2,
            sPokedexAreaMapAffine_Gfx.as_ptr(),
            sPokedexAreaMapAffine_Tilemap.as_ptr(),
            64,
            1,
        )
    };
    {
        SetBgAttribute(bg, BG_ATTR_METRIC, metric)
    };
    if mode != 0 {
        // Has no effect: BG_ATTR_TYPE can't be set this way.
        {
            SetBgAttribute(bg, BG_ATTR_TYPE, BG_TYPE_AFFINE)
        };
    }
    {
        DecompressAndCopyTileDataToVram(
            bg,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(gfx.cast_mut().cast())
            },
            0,
            u16::from(offset),
            0,
        )
    };
    let buffer = {
        DecompressAndCopyTileDataToVram(
            bg,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(tilemap.cast_mut().cast())
            },
            0,
            0,
            1,
        )
    };
    {
        AddValToTilemapBuffer(buffer.cast(), i32::from(offset), size, size, affine)
    };

    {
        ChangeBgX(bg, 0, BG_COORD_SET)
    };
    {
        ChangeBgY(bg, 0, BG_COORD_SET)
    };
    {
        SetBgAttribute(bg, BG_ATTR_PALETTEMODE, 1)
    };
    let words = (sPokedexAreaMap_Pal.0.len() / 4) as u32;
    let dest = {
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;))
            .cast::<[u16; crate::ffi::PLTT_BUFFER_SIZE]>()
            .cast::<u16>()
            .add(MAP_PALETTE_INDEX)
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            CpuSet(
                sPokedexAreaMap_Pal.as_ptr().cast(),
                dest.ptr().cast(),
                CPU_SET_32BIT | words,
            )
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            bg_num.write(bg)
        }
    };
}

#[unsafe(no_mangle)]
pub fn TryShowPokedexAreaMap() -> u32 {
    if { FreeTempTileDataBuffersIfPossible() } == 0 {
        let bg = { crate::global::Loan::to(crate::gl!(&BG_NUM)).read().read() };
        {
            ShowBg(bg)
        };
        0
    } else {
        1
    }
}

#[unsafe(no_mangle)]
pub fn FreePokedexAreaMapBgNum() {
    let bg_num = { crate::global::Loan::to(crate::gl!(&BG_NUM)).read() };
    if !bg_num.is_null() {
        {
            Free(bg_num.ptr())
        };
        {
            crate::global::Loan::to(crate::gl!(&BG_NUM)).write(crate::global::Link::NULL)
        };
    }
}

#[unsafe(no_mangle)]
pub fn PokedexAreaMapChangeBgY(move_: u32) {
    let bg = { crate::global::Loan::to(crate::gl!(&BG_NUM)).read().read() };
    {
        ChangeBgY(bg, move_.wrapping_mul(0x100) as i32, BG_COORD_SET)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_bitfields_unpack_like_gcc() {
        // bg 2, offset 0x5a, mode 1, unk all ones
        let bits = 2 | (0x5a << 2) | (1 << 10) | (0xfffff << 12);
        assert_eq!(template_fields(bits), (2, 0x5a, 1));
    }
}
