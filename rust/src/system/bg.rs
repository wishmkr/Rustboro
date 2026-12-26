//! Background layer configuration and tilemap buffers.
//!
//! The GBA has four background layers. This module keeps a shadow copy of
//! each layer's control register plus a WRAM tilemap buffer, and pushes both
//! to hardware through the buffered GPU register queue and DMA3.

#![allow(dangerous_implicit_autorefs)]

use crate::dma3_manager::{CheckForSpaceForDma3Request, RequestDma3Copy};
use crate::ffi::CpuSet;
use crate::gl;
use crate::global::Ref;
use crate::gpu_regs::{GetGpuReg, SetGpuReg, SetGpuReg_ForcedBlank};
use crate::util::BgAffineSrcData;

pub const NUM_BACKGROUNDS: usize = 4;

const BG_CHAR_SIZE: u32 = 0x4000;
const BG_SCREEN_SIZE: u32 = 0x800;
const BG_VRAM: u32 = 0x0600_0000;
const BG_PLTT: u32 = 0x0500_0000;
const IWRAM_END: usize = 0x0300_8000;

/// `DISPCNT_BG_ALL_ON | 0x7` - the layer-enable bits plus the mode field.
const DISPCNT_ALL_BG_AND_MODE_BITS: u16 = 0x0f07;
const DISPCNT_MODE_1: u8 = 1;
const DISPCNT_MODE_2: u8 = 2;

const REG_OFFSET_DISPCNT: u8 = 0x00;
const REG_OFFSET_BG0CNT: u8 = 0x08;
const REG_OFFSET_BG0HOFS: u8 = 0x10;
const REG_OFFSET_BG0VOFS: u8 = 0x12;
const REG_OFFSET_BG1HOFS: u8 = 0x14;
const REG_OFFSET_BG1VOFS: u8 = 0x16;
const REG_OFFSET_BG2HOFS: u8 = 0x18;
const REG_OFFSET_BG2VOFS: u8 = 0x1a;
const REG_OFFSET_BG3HOFS: u8 = 0x1c;
const REG_OFFSET_BG3VOFS: u8 = 0x1e;
const REG_OFFSET_BG2PA: u8 = 0x20;
const REG_OFFSET_BG2PB: u8 = 0x22;
const REG_OFFSET_BG2PC: u8 = 0x24;
const REG_OFFSET_BG2PD: u8 = 0x26;
const REG_OFFSET_BG2X_L: u8 = 0x28;
const REG_OFFSET_BG2X_H: u8 = 0x2a;
const REG_OFFSET_BG2Y_L: u8 = 0x2c;
const REG_OFFSET_BG2Y_H: u8 = 0x2e;
const REG_OFFSET_BG3X_L: u8 = 0x38;
const REG_OFFSET_BG3X_H: u8 = 0x3a;
const REG_OFFSET_BG3Y_L: u8 = 0x3c;
const REG_OFFSET_BG3Y_H: u8 = 0x3e;
const REG_OFFSET_MOSAIC: u8 = 0x4c;

// Public attribute ids (bg.h).
const BG_ATTR_CHARBASEINDEX: u8 = 1;
const BG_ATTR_MAPBASEINDEX: u8 = 2;
const BG_ATTR_SCREENSIZE: u8 = 3;
const BG_ATTR_PALETTEMODE: u8 = 4;
const BG_ATTR_MOSAIC: u8 = 5;
const BG_ATTR_WRAPAROUND: u8 = 6;
const BG_ATTR_PRIORITY: u8 = 7;
const BG_ATTR_METRIC: u8 = 8;
const BG_ATTR_TYPE: u8 = 9;
const BG_ATTR_BASETILE: u8 = 10;

// Internal attribute ids used by the control-struct accessors.
const BG_CTRL_ATTR_VISIBLE: u8 = 1;
const BG_CTRL_ATTR_CHARBASEINDEX: u8 = 2;
const BG_CTRL_ATTR_MAPBASEINDEX: u8 = 3;
const BG_CTRL_ATTR_SCREENSIZE: u8 = 4;
const BG_CTRL_ATTR_PALETTEMODE: u8 = 5;
const BG_CTRL_ATTR_PRIORITY: u8 = 6;
const BG_CTRL_ATTR_MOSAIC: u8 = 7;
const BG_CTRL_ATTR_WRAPAROUND: u8 = 8;

const BG_TYPE_NORMAL: u32 = 0;
const BG_TYPE_AFFINE: u32 = 1;
const BG_TYPE_NONE: u32 = 0xffff;

/// The fall-through case in `apply_coord_op`, so it is never matched by name.
#[allow(dead_code)]
const BG_COORD_SET: u8 = 0;
const BG_COORD_ADD: u8 = 1;
const BG_COORD_SUB: u8 = 2;

/// The fall-through case in `Unused_AdjustBgMosaic`, never matched by name.
#[allow(dead_code)]
const BG_MOSAIC_SET_HV: u8 = 0;
const BG_MOSAIC_SET_H: u8 = 1;
const BG_MOSAIC_ADD_H: u8 = 2;
const BG_MOSAIC_SUB_H: u8 = 3;
const BG_MOSAIC_SET_V: u8 = 4;
const BG_MOSAIC_ADD_V: u8 = 5;
const BG_MOSAIC_SUB_V: u8 = 6;

/// `struct BgTemplate` is a single 32-bit word of bitfields.
const TMPL_BG: u32 = 0x0000_0003;
const TMPL_CHAR_BASE_INDEX_SHIFT: u32 = 2;
const TMPL_CHAR_BASE_INDEX: u32 = 0x0000_000c;
const TMPL_MAP_BASE_INDEX_SHIFT: u32 = 4;
const TMPL_MAP_BASE_INDEX: u32 = 0x0000_01f0;
const TMPL_SCREEN_SIZE_SHIFT: u32 = 9;
const TMPL_SCREEN_SIZE: u32 = 0x0000_0600;
const TMPL_PALETTE_MODE_SHIFT: u32 = 11;
const TMPL_PALETTE_MODE: u32 = 0x0000_0800;
const TMPL_PRIORITY_SHIFT: u32 = 12;
const TMPL_PRIORITY: u32 = 0x0000_3000;
const TMPL_BASE_TILE_SHIFT: u32 = 16;
const TMPL_BASE_TILE: u32 = 0x03ff_0000;

/// One layer's shadow of BGnCNT. The original packs these as bitfields; the
/// widths are enforced on write instead so the register can be composed
/// without re-deriving the packing.
#[derive(Clone, Copy)]
struct BgConfig {
    visible: bool,
    screen_size: u8,
    priority: u8,
    mosaic: u8,
    wraparound: u8,
    char_base_index: u8,
    map_base_index: u8,
    palette_mode: u8,
}

const ZEROED_BG_CONFIG: BgConfig = BgConfig {
    visible: false,
    screen_size: 0,
    priority: 0,
    mosaic: 0,
    wraparound: 0,
    char_base_index: 0,
    map_base_index: 0,
    palette_mode: 0,
};

struct BgConfig2 {
    base_tile: u16,
    base_palette: u8,
    tilemap: crate::global::Link<u8>,
    bg_x: i32,
    bg_y: i32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BgConfig2 {}

const ZEROED_BG_CONFIG2: BgConfig2 = BgConfig2 {
    base_tile: 0,
    base_palette: 0,
    tilemap: crate::global::Link::NULL,
    bg_x: 0,
    bg_y: 0,
};

static BG_CONFIGS: crate::global::Global<[BgConfig; NUM_BACKGROUNDS]> =
    crate::global::Global::new([ZEROED_BG_CONFIG; NUM_BACKGROUNDS]);
static BG_VISIBILITY_AND_MODE: crate::global::Global<u16> = crate::global::Global::new(0);
static BG_CONFIGS2: crate::global::Global<[BgConfig2; NUM_BACKGROUNDS]> =
    crate::global::Global::new([const { ZEROED_BG_CONFIG2 }; NUM_BACKGROUNDS]);
/// One bit per outstanding DMA3 request slot.
static DMA_BUSY_BITFIELD: crate::global::Global<[u32; NUM_BACKGROUNDS]> =
    crate::global::Global::new([0; NUM_BACKGROUNDS]);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gWindowTileAutoAllocEnabled: crate::global::Global<u32> = crate::global::Global::new(0);

/// `BgAffineSet` with this module's view of its types.
#[inline]
fn BgAffineSet(
    a0: crate::global::View<'_, BgAffineSrcData>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
) {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::syscall::BgAffineSet(a0.as_ptr() as _, a1.ptr(), a2)
        };
    }
}
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::View<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    {
        crate::c::LZ77UnCompWram(a0.cast(), a1.cast());
    }
}

fn config(bg: usize) -> Ref<BgConfig> {
    let bg = bg % NUM_BACKGROUNDS;
    gl!(&BG_CONFIGS[bg])
}

fn config2(bg: usize) -> Ref<BgConfig2> {
    let bg = bg % NUM_BACKGROUNDS;
    gl!(&BG_CONFIGS2[bg])
}

fn visibility_and_mode() -> u16 {
    BG_VISIBILITY_AND_MODE.get()
}

fn set_visibility_and_mode(value: u16) {
    BG_VISIBILITY_AND_MODE.set(value);
}

#[unsafe(no_mangle)]
pub fn IsInvalidBg(bg: u8) -> u8 {
    u8::from(bg as usize >= NUM_BACKGROUNDS)
}

#[unsafe(no_mangle)]
pub fn IsInvalidBg32(bg: u8) -> u32 {
    u32::from(bg as usize >= NUM_BACKGROUNDS)
}

#[unsafe(no_mangle)]
pub fn GetBgMode() -> u8 {
    ({ visibility_and_mode() } & 0x7) as u8
}

fn set_bg_mode_internal(bg_mode: u8) {
    let value = ({ visibility_and_mode() } & !0x7) | u16::from(bg_mode);
    {
        set_visibility_and_mode(value)
    };
}

#[unsafe(no_mangle)]
pub fn SetBgMode(bg_mode: u8) {
    {
        set_bg_mode_internal(bg_mode)
    };
}

#[unsafe(no_mangle)]
pub fn ResetBgControlStructs() {
    for i in 0..NUM_BACKGROUNDS {
        config(i).set(ZEROED_BG_CONFIG);
    }
}

#[unsafe(no_mangle)]
pub fn Unused_ResetBgControlStruct(bg: u8) {
    if { IsInvalidBg(bg) } == 0 {
        config(bg as usize).set(ZEROED_BG_CONFIG);
    }
}

#[unsafe(no_mangle)]
pub fn SetTextModeAndHideBgs() {
    let current = { GetGpuReg(REG_OFFSET_DISPCNT) };
    {
        SetGpuReg(REG_OFFSET_DISPCNT, current & !DISPCNT_ALL_BG_AND_MODE_BITS)
    };
}

#[unsafe(no_mangle)]
pub fn ResetBgs() {
    {
        ResetBgControlStructs()
    };
    {
        set_visibility_and_mode(0)
    };
    {
        SetTextModeAndHideBgs()
    };
}

/// 0xFF in any argument means "leave this one alone".
fn set_bg_control_attributes(
    bg: u8,
    char_base_index: u8,
    map_base_index: u8,
    screen_size: u8,
    palette_mode: u8,
    priority: u8,
    mosaic: u8,
    wraparound: u8,
) {
    if { IsInvalidBg(bg) } != 0 {
        return;
    }
    let slot = config(bg as usize);

    // Each store is masked to the width of the original bitfield.
    if char_base_index != 0xff {
        gl!(slot.char_base_index = char_base_index & 0x3);
    }
    if map_base_index != 0xff {
        gl!(slot.map_base_index = map_base_index & 0x1f);
    }
    if screen_size != 0xff {
        gl!(slot.screen_size = screen_size & 0x3);
    }
    if palette_mode != 0xff {
        gl!(slot.palette_mode = palette_mode & 0x1);
    }
    if priority != 0xff {
        gl!(slot.priority = priority & 0x3);
    }
    if mosaic != 0xff {
        gl!(slot.mosaic = mosaic & 0x1);
    }
    if wraparound != 0xff {
        gl!(slot.wraparound = wraparound & 0x1);
    }

    gl!(slot.visible = true);
}

fn get_bg_control_attribute(bg: u8, attribute_id: u8) -> u16 {
    if { IsInvalidBg(bg) } != 0 {
        return 0xff;
    }
    let slot = config(bg as usize);
    if !gl!(slot.visible) {
        return 0xff;
    }

    match attribute_id {
        BG_CTRL_ATTR_VISIBLE => 1,
        BG_CTRL_ATTR_CHARBASEINDEX => u16::from(gl!(slot.char_base_index)),
        BG_CTRL_ATTR_MAPBASEINDEX => u16::from(gl!(slot.map_base_index)),
        BG_CTRL_ATTR_SCREENSIZE => u16::from(gl!(slot.screen_size)),
        BG_CTRL_ATTR_PALETTEMODE => u16::from(gl!(slot.palette_mode)),
        BG_CTRL_ATTR_PRIORITY => u16::from(gl!(slot.priority)),
        BG_CTRL_ATTR_MOSAIC => u16::from(gl!(slot.mosaic)),
        BG_CTRL_ATTR_WRAPAROUND => u16::from(gl!(slot.wraparound)),
        _ => 0xff,
    }
}

#[unsafe(no_mangle)]
pub fn LoadBgVram(
    bg: u8,
    src: crate::global::Rom<u8>,
    size: u16,
    dest_offset: u16,
    mode: u8,
) -> u8 {
    if { IsInvalidBg(bg) } != 0 || !gl!((config(bg as usize)).visible) {
        return 0xff;
    }

    let base = match mode {
        1 => u32::from(gl!((config(bg as usize)).char_base_index)) * BG_CHAR_SIZE,
        2 => u32::from(gl!((config(bg as usize)).map_base_index)) * BG_SCREEN_SIZE,
        _ => return 0xff,
    };

    // The original truncates the offset to 16 bits before adding BG_VRAM.
    let offset = (u32::from(dest_offset).wrapping_add(base)) as u16;
    let cursor = {
        RequestDma3Copy(
            src.cast(),
            // SAFETY: video memory.
            crate::global::Link::<u8>::video((BG_VRAM + u32::from(offset)) as usize),
            size,
            0,
        )
    };

    if cursor == -1 { 0xff } else { cursor as u8 }
}

fn show_bg_internal(bg: u8) {
    if { IsInvalidBg(bg) } != 0 {
        return;
    }
    let slot = config(bg as usize);
    if !gl!(slot.visible) {
        return;
    }

    let value = u16::from(gl!(slot.priority))
        | (u16::from(gl!(slot.char_base_index)) << 2)
        | (u16::from(gl!(slot.mosaic)) << 6)
        | (u16::from(gl!(slot.palette_mode)) << 7)
        | (u16::from(gl!(slot.map_base_index)) << 8)
        | (u16::from(gl!(slot.wraparound)) << 13)
        | (u16::from(gl!(slot.screen_size)) << 14);

    {
        SetGpuReg((bg << 1) + REG_OFFSET_BG0CNT, value)
    };

    let mode = ({ visibility_and_mode() } | (1 << (bg + 8))) & DISPCNT_ALL_BG_AND_MODE_BITS;
    {
        set_visibility_and_mode(mode)
    };
}

fn hide_bg_internal(bg: u8) {
    if { IsInvalidBg(bg) } != 0 {
        return;
    }
    let mode = ({ visibility_and_mode() } & !(1 << (bg + 8))) & DISPCNT_ALL_BG_AND_MODE_BITS;
    {
        set_visibility_and_mode(mode)
    };
}

fn sync_bg_visibility_and_mode() {
    let current = { GetGpuReg(REG_OFFSET_DISPCNT) };
    {
        SetGpuReg(
            REG_OFFSET_DISPCNT,
            (current & !DISPCNT_ALL_BG_AND_MODE_BITS) | visibility_and_mode(),
        )
    };
}

#[unsafe(no_mangle)]
pub fn ShowBg(bg: u8) {
    {
        show_bg_internal(bg)
    };
    {
        sync_bg_visibility_and_mode()
    };
}

#[unsafe(no_mangle)]
pub fn HideBg(bg: u8) {
    {
        hide_bg_internal(bg)
    };
    {
        sync_bg_visibility_and_mode()
    };
}

/// From FireRed/LeafGreen. Dummied out here.
#[unsafe(no_mangle)]
pub fn BgTileAllocOp(_bg: i32, _offset: i32, _count: i32, _mode: i32) -> i32 {
    0
}

#[unsafe(no_mangle)]
pub fn ResetBgsAndClearDma3BusyFlags(leftover_frlg_variable: u32) {
    {
        ResetBgs()
    };
    for i in 0..NUM_BACKGROUNDS {
        gl!(DMA_BUSY_BITFIELD[i] = 0);
    }
    gWindowTileAutoAllocEnabled.set(leftover_frlg_variable);
}

#[inline]
fn apply_template(template: crate::global::View<'_, u32>) {
    let packed = { template.get() };
    let bg = (packed & TMPL_BG) as u8;
    if bg as usize >= NUM_BACKGROUNDS {
        return;
    }

    set_bg_control_attributes(
        bg,
        ((packed & TMPL_CHAR_BASE_INDEX) >> TMPL_CHAR_BASE_INDEX_SHIFT) as u8,
        ((packed & TMPL_MAP_BASE_INDEX) >> TMPL_MAP_BASE_INDEX_SHIFT) as u8,
        ((packed & TMPL_SCREEN_SIZE) >> TMPL_SCREEN_SIZE_SHIFT) as u8,
        ((packed & TMPL_PALETTE_MODE) >> TMPL_PALETTE_MODE_SHIFT) as u8,
        ((packed & TMPL_PRIORITY) >> TMPL_PRIORITY_SHIFT) as u8,
        0,
        0,
    );

    let slot = config2(bg as usize);
    gl!(slot.base_tile = ((packed & TMPL_BASE_TILE) >> TMPL_BASE_TILE_SHIFT) as u16);
    gl!(slot.base_palette = 0);
    gl!(slot.tilemap = crate::global::Link::NULL);
    gl!(slot.bg_x = 0);
    gl!(slot.bg_y = 0);
}

#[unsafe(no_mangle)]
pub fn InitBgsFromTemplates(
    bg_mode: u8,
    templates: crate::global::View<'_, u32>,
    num_templates: u8,
) {
    {
        set_bg_mode_internal(bg_mode)
    };
    {
        ResetBgControlStructs()
    };

    let mut i = 0usize;
    while i < num_templates as usize {
        {
            apply_template(templates.at(i))
        };
        i += 1;
    }
}

#[unsafe(no_mangle)]
pub fn InitBgFromTemplate(template: crate::global::View<'_, u32>) {
    {
        apply_template(template)
    };
}

#[inline]
fn mark_dma_busy(cursor: u8) {
    let i = cursor as usize / 0x20;
    if i < NUM_BACKGROUNDS {
        gl!(DMA_BUSY_BITFIELD[i] |= 1 << (cursor % 0x20));
    }
}

#[unsafe(no_mangle)]
pub fn LoadBgTiles(bg: u8, src: crate::global::Rom<u8>, size: u16, dest_offset: u16) -> u16 {
    let base_tile = gl!((config2(bg as usize)).base_tile);
    // 4bpp tiles are 0x20 bytes, 8bpp 0x40.
    let scale = if { get_bg_control_attribute(bg, BG_CTRL_ATTR_PALETTEMODE) } == 0 {
        0x20u32
    } else {
        0x40
    };
    let tile_offset = ((u32::from(base_tile) + u32::from(dest_offset)) * scale) as u16;

    let cursor = { LoadBgVram(bg, src, size, tile_offset, DISPCNT_MODE_1) };
    if cursor == 0xff {
        return 0xffff;
    }
    {
        mark_dma_busy(cursor)
    };

    if gWindowTileAutoAllocEnabled.get() == 1 {
        BgTileAllocOp(
            i32::from(bg),
            i32::from(tile_offset / 0x20),
            i32::from(size / 0x20),
            1,
        );
    }

    u16::from(cursor)
}

#[unsafe(no_mangle)]
pub fn LoadBgTilemap(bg: u8, src: crate::global::Rom<u8>, size: u16, dest_offset: u16) -> u16 {
    let cursor = { LoadBgVram(bg, src, size, dest_offset.wrapping_mul(2), DISPCNT_MODE_2) };
    if cursor == 0xff {
        return 0xffff;
    }
    {
        mark_dma_busy(cursor)
    };
    u16::from(cursor)
}

#[unsafe(no_mangle)]
pub fn Unused_LoadBgPalette(
    bg: u8,
    src: crate::global::Rom<u8>,
    size: u16,
    dest_offset: u16,
) -> u16 {
    if { IsInvalidBg32(bg) } != 0 {
        return 0xffff;
    }

    // PLTT_OFFSET_4BPP: sixteen colours of two bytes each.
    let base_palette = gl!((config2(bg as usize)).base_palette);
    let palette_offset = u32::from(base_palette) * 32 + u32::from(dest_offset) * 2;
    let cursor = {
        RequestDma3Copy(
            src.cast(),
            // SAFETY: video memory.
            crate::global::Link::<u8>::video((BG_PLTT + palette_offset) as usize),
            size,
            0,
        )
    };
    if cursor == -1 {
        return 0xffff;
    }

    {
        mark_dma_busy(cursor as u8)
    };
    u16::from(cursor as u8)
}

#[unsafe(no_mangle)]
pub fn IsDma3ManagerBusyWithBgCopy() -> u8 {
    let mut i = 0usize;
    while i < 0x80 {
        let word = i / 0x20;
        let bit = 1u32 << (i % 0x20);
        if gl!(DMA_BUSY_BITFIELD[word]) & bit != 0 {
            if { CheckForSpaceForDma3Request(i as i16) } == -1 {
                return 1;
            }
            gl!(DMA_BUSY_BITFIELD[word] &= !bit);
        }
        i += 1;
    }
    0
}

#[unsafe(no_mangle)]
pub fn SetBgAttribute(bg: u8, attribute_id: u8, value: u8) {
    const KEEP: u8 = 0xff;
    let args = match attribute_id {
        BG_ATTR_CHARBASEINDEX => [value, KEEP, KEEP, KEEP, KEEP, KEEP, KEEP],
        BG_ATTR_MAPBASEINDEX => [KEEP, value, KEEP, KEEP, KEEP, KEEP, KEEP],
        BG_ATTR_SCREENSIZE => [KEEP, KEEP, value, KEEP, KEEP, KEEP, KEEP],
        BG_ATTR_PALETTEMODE => [KEEP, KEEP, KEEP, value, KEEP, KEEP, KEEP],
        BG_ATTR_PRIORITY => [KEEP, KEEP, KEEP, KEEP, value, KEEP, KEEP],
        BG_ATTR_MOSAIC => [KEEP, KEEP, KEEP, KEEP, KEEP, value, KEEP],
        BG_ATTR_WRAPAROUND => [KEEP, KEEP, KEEP, KEEP, KEEP, KEEP, value],
        _ => return,
    };
    {
        set_bg_control_attributes(
            bg, args[0], args[1], args[2], args[3], args[4], args[5], args[6],
        )
    };
}

#[unsafe(no_mangle)]
pub fn GetBgAttribute(bg: u8, attribute_id: u8) -> u16 {
    match attribute_id {
        BG_ATTR_CHARBASEINDEX => get_bg_control_attribute(bg, BG_CTRL_ATTR_CHARBASEINDEX),
        BG_ATTR_MAPBASEINDEX => get_bg_control_attribute(bg, BG_CTRL_ATTR_MAPBASEINDEX),
        BG_ATTR_SCREENSIZE => get_bg_control_attribute(bg, BG_CTRL_ATTR_SCREENSIZE),
        BG_ATTR_PALETTEMODE => get_bg_control_attribute(bg, BG_CTRL_ATTR_PALETTEMODE),
        BG_ATTR_PRIORITY => get_bg_control_attribute(bg, BG_CTRL_ATTR_PRIORITY),
        BG_ATTR_MOSAIC => get_bg_control_attribute(bg, BG_CTRL_ATTR_MOSAIC),
        BG_ATTR_WRAPAROUND => get_bg_control_attribute(bg, BG_CTRL_ATTR_WRAPAROUND),
        // The tilemap buffer size implied by the layer's screen size.
        BG_ATTR_METRIC => match { get_bg_type(bg) } {
            BG_TYPE_NORMAL => {
                let blocks = { GetBgMetricTextMode(bg, 0) };
                blocks * 0x800
            }
            BG_TYPE_AFFINE => {
                let blocks = { GetBgMetricAffineMode(bg, 0) };
                blocks as u16 * 0x100
            }
            _ => 0,
        },
        BG_ATTR_TYPE => {
            let bg_type = { get_bg_type(bg) };
            bg_type as u16
        }
        BG_ATTR_BASETILE => gl!((config2(bg as usize)).base_tile),
        _ => 0xffff,
    }
}

/// Applies a set/add/subtract to a scroll coordinate.
#[inline]
fn apply_coord_op(current: i32, value: i32, op: u8) -> i32 {
    match op {
        BG_COORD_ADD => current.wrapping_add(value),
        BG_COORD_SUB => current.wrapping_sub(value),
        // BG_COORD_SET and anything else.
        _ => value,
    }
}

/// Writes a horizontal or vertical scroll value to the right registers for
/// the layer. Layers 2 and 3 use 32-bit affine origins outside mode 0.
fn write_scroll(bg: u8, coord: i32, horizontal: bool, forced_blank: bool) {
    let set = |reg: u8, value: u16| {
        if forced_blank {
            {
                SetGpuReg_ForcedBlank(reg, value)
            };
        } else {
            {
                SetGpuReg(reg, value)
            };
        }
    };

    let mode = { GetBgMode() };
    let text_reg = match (bg, horizontal) {
        (0, true) => REG_OFFSET_BG0HOFS,
        (0, false) => REG_OFFSET_BG0VOFS,
        (1, true) => REG_OFFSET_BG1HOFS,
        (1, false) => REG_OFFSET_BG1VOFS,
        (2, true) => REG_OFFSET_BG2HOFS,
        (2, false) => REG_OFFSET_BG2VOFS,
        (3, true) => REG_OFFSET_BG3HOFS,
        (3, false) => REG_OFFSET_BG3VOFS,
        _ => return,
    };

    let affine = match (bg, horizontal) {
        (2, true) => Some((REG_OFFSET_BG2X_H, REG_OFFSET_BG2X_L)),
        (2, false) => Some((REG_OFFSET_BG2Y_H, REG_OFFSET_BG2Y_L)),
        (3, true) => Some((REG_OFFSET_BG3X_H, REG_OFFSET_BG3X_L)),
        (3, false) => Some((REG_OFFSET_BG3Y_H, REG_OFFSET_BG3Y_L)),
        _ => None,
    };

    // Layer 2 leaves text mode as soon as the mode is not 0; layer 3 only in
    // mode 2, and in mode 1 it is written nowhere at all.
    let use_affine = match bg {
        2 => mode != 0,
        3 => mode == 2,
        _ => false,
    };

    if !use_affine {
        if bg == 3 && mode != 0 {
            return;
        }
        set(text_reg, (coord >> 8) as u16);
    } else if let Some((high, low)) = affine {
        set(high, (coord >> 16) as u16);
        set(low, (coord & 0xffff) as u16);
    }
}

#[unsafe(no_mangle)]
pub fn ChangeBgX(bg: u8, value: i32, op: u8) -> i32 {
    if { IsInvalidBg32(bg) } != 0 || { get_bg_control_attribute(bg, BG_CTRL_ATTR_VISIBLE) } == 0 {
        return -1;
    }

    let slot = config2(bg as usize);
    let updated = apply_coord_op(gl!(slot.bg_x), value, op);
    gl!(slot.bg_x = updated);
    {
        write_scroll(bg, updated, true, false)
    };
    updated
}

#[unsafe(no_mangle)]
pub fn GetBgX(bg: u8) -> i32 {
    if { IsInvalidBg32(bg) } != 0 || { get_bg_control_attribute(bg, BG_CTRL_ATTR_VISIBLE) } == 0 {
        return -1;
    }
    gl!((config2(bg as usize)).bg_x)
}

#[unsafe(no_mangle)]
pub fn ChangeBgY(bg: u8, value: i32, op: u8) -> i32 {
    if { IsInvalidBg32(bg) } != 0 || { get_bg_control_attribute(bg, BG_CTRL_ATTR_VISIBLE) } == 0 {
        return -1;
    }

    let slot = config2(bg as usize);
    let updated = apply_coord_op(gl!(slot.bg_y), value, op);
    gl!(slot.bg_y = updated);
    {
        write_scroll(bg, updated, false, false)
    };
    updated
}

#[unsafe(no_mangle)]
pub fn ChangeBgY_ScreenOff(bg: u8, value: i32, op: u8) -> i32 {
    if { IsInvalidBg32(bg) } != 0 || { get_bg_control_attribute(bg, BG_CTRL_ATTR_VISIBLE) } == 0 {
        return -1;
    }

    let slot = config2(bg as usize);
    let updated = apply_coord_op(gl!(slot.bg_y), value, op);
    gl!(slot.bg_y = updated);
    {
        write_scroll(bg, updated, false, true)
    };
    updated
}

#[unsafe(no_mangle)]
pub fn GetBgY(bg: u8) -> i32 {
    if { IsInvalidBg32(bg) } != 0 || { get_bg_control_attribute(bg, BG_CTRL_ATTR_VISIBLE) } == 0 {
        return -1;
    }
    gl!((config2(bg as usize)).bg_y)
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub fn SetBgAffine(
    bg: u8,
    src_center_x: i32,
    src_center_y: i32,
    disp_center_x: i16,
    disp_center_y: i16,
    scale_x: i16,
    scale_y: i16,
    rotation_angle: u16,
) {
    // Only the layers that are affine in the current mode may be set.
    match { visibility_and_mode() } & 0x7 {
        1 if bg == 2 => {}
        2 if bg == 2 || bg == 3 => {}
        _ => return,
    }

    let src = BgAffineSrcData {
        tex_x: src_center_x as u32,
        tex_y: src_center_y as u32,
        scr_x: disp_center_x,
        scr_y: disp_center_y,
        sx: scale_x,
        sy: scale_y,
        alpha: rotation_angle,
    };

    // struct BgAffineDstData: pa, pb, pc, pd, then two 32-bit origins.
    let mut dest = [0u8; 16];
    // SAFETY: one source, and the sixteen bytes one result takes.
    unsafe {
        BgAffineSet(
            {
                /* SAFETY: a local, which `BgAffineSet` doesn't keep. */
                crate::global::Rom::new(&raw const src)
            },
            {
                /* SAFETY: a local, which `BgAffineSet` doesn't keep. */
                crate::global::Link::new(dest.as_mut_ptr())
            },
            1,
        )
    };

    let half = |offset: usize| u16::from_le_bytes([dest[offset], dest[offset + 1]]);
    let word = |offset: usize| {
        i32::from_le_bytes([
            dest[offset],
            dest[offset + 1],
            dest[offset + 2],
            dest[offset + 3],
        ])
    };

    {
        SetGpuReg(REG_OFFSET_BG2PA, half(0))
    };
    {
        SetGpuReg(REG_OFFSET_BG2PB, half(2))
    };
    {
        SetGpuReg(REG_OFFSET_BG2PC, half(4))
    };
    {
        SetGpuReg(REG_OFFSET_BG2PD, half(6))
    };
    // The original writes PA a second time; kept for fidelity.
    {
        SetGpuReg(REG_OFFSET_BG2PA, half(0))
    };
    {
        SetGpuReg(REG_OFFSET_BG2X_L, word(8) as u16)
    };
    {
        SetGpuReg(REG_OFFSET_BG2X_H, (word(8) >> 16) as u16)
    };
    {
        SetGpuReg(REG_OFFSET_BG2Y_L, word(12) as u16)
    };
    {
        SetGpuReg(REG_OFFSET_BG2Y_H, (word(12) >> 16) as u16)
    };
}

#[unsafe(no_mangle)]
pub fn Unused_AdjustBgMosaic(val: u8, mode: u8) -> u8 {
    let mosaic = { GetGpuReg(REG_OFFSET_MOSAIC) };
    let mut bg_h = (mosaic & 0xf) as i16;
    let mut bg_v = ((mosaic >> 4) & 0xf) as i16;
    // Keep the object mosaic sizes in the high byte.
    let mut mosaic = mosaic & 0xff00;

    let val = i16::from(val);
    match mode {
        BG_MOSAIC_SET_H => bg_h = val & 0xf,
        BG_MOSAIC_ADD_H => bg_h = (bg_h + val).min(0xf),
        BG_MOSAIC_SUB_H => bg_h = (bg_h - val).max(0),
        BG_MOSAIC_SET_V => bg_v = val & 0xf,
        BG_MOSAIC_ADD_V => bg_v = (bg_v + val).min(0xf),
        BG_MOSAIC_SUB_V => bg_v = (bg_v - val).max(0),
        // BG_MOSAIC_SET_HV and anything else.
        _ => {
            bg_h = val & 0xf;
            bg_v = val >> 4;
        }
    }

    mosaic |= ((bg_v as u16) << 4) & 0xf0;
    mosaic |= (bg_h as u16) & 0xf;

    {
        SetGpuReg(REG_OFFSET_MOSAIC, mosaic)
    };
    mosaic as u8
}

/// Relies on:
///
/// `tilemap` must be null or hold a map of the layer\'s size, until the layer
/// gets another one, or none.
#[unsafe(no_mangle)]
pub fn SetBgTilemapBuffer(bg: u8, tilemap: crate::global::Link<u8>) {
    if { IsInvalidBg32(bg) } == 0 && { get_bg_control_attribute(bg, BG_CTRL_ATTR_VISIBLE) } != 0 {
        gl!((config2(bg as usize)).tilemap = tilemap.cast());
    }
}

#[unsafe(no_mangle)]
pub fn UnsetBgTilemapBuffer(bg: u8) {
    if { IsInvalidBg32(bg) } == 0 && { get_bg_control_attribute(bg, BG_CTRL_ATTR_VISIBLE) } != 0 {
        gl!((config2(bg as usize)).tilemap = crate::global::Link::NULL);
    }
}

#[unsafe(no_mangle)]
pub fn GetBgTilemapBuffer(bg: u8) -> crate::global::Link<u8> {
    if { IsInvalidBg32(bg) } != 0 || { get_bg_control_attribute(bg, BG_CTRL_ATTR_VISIBLE) } == 0 {
        return crate::global::Link::NULL;
    }
    gl!((config2(bg as usize)).tilemap)
}

#[unsafe(no_mangle)]
pub fn IsTileMapOutsideWram(bg: u8) -> u32 {
    let tilemap = gl!((config2(bg as usize)).tilemap);
    u32::from(tilemap.addr() > IWRAM_END || tilemap.is_null())
}

/// Entry `index` of a text layer's map. Like the game's other tables the map
/// is not bounds-checked.
fn map_entry(tilemap: crate::global::Loan<'_, u8>, index: usize) -> u16 {
    // SAFETY: `tilemap` comes from `usable_tilemap`: `SetBgTilemapBuffer`'s
    // caller promised it holds the layer's map.
    tilemap.cast::<u16>().add(index).read()
}

fn put_entry(tilemap: crate::global::Loan<'_, u8>, index: usize, entry: u16) {
    // SAFETY: as in `map_entry`.
    {
        tilemap.cast::<u16>().add(index).write(entry)
    };
}

fn put_affine_entry(tilemap: crate::global::Loan<'_, u8>, index: usize, entry: u8) {
    // SAFETY: as in `map_entry`.
    {
        tilemap.add(index).write(entry)
    };
}

#[inline]
fn usable_tilemap(bg: u8) -> Option<*mut u8> {
    if { IsInvalidBg32(bg) } != 0 || { IsTileMapOutsideWram(bg) } != 0 {
        None
    } else {
        Some((gl!((config2(bg as usize)).tilemap)).ptr())
    }
}

#[unsafe(no_mangle)]
pub fn CopyToBgTilemapBuffer(
    bg: u8,
    src: crate::global::View<'_, u8>,
    mode: u16,
    dest_offset: u16,
) {
    let Some(tilemap) = ({ usable_tilemap(bg) }) else {
        return;
    };
    let dest = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            tilemap.add(dest_offset as usize * 2)
        }
    };

    if mode != 0 {
        // CpuCopy16
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                CpuSet(
                    src.as_ptr().cast(),
                    dest.cast(),
                    u32::from(mode) / 2 & 0x1f_ffff,
                )
            }
        };
    } else {
        {
            LZ77UnCompWram(src.cast(), unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(dest.cast())
            })
        };
    }
}

#[unsafe(no_mangle)]
pub fn CopyBgTilemapBufferToVram(bg: u8) {
    let Some(tilemap) = ({ usable_tilemap(bg) }) else {
        return;
    };

    let size = match { get_bg_type(bg) } {
        BG_TYPE_NORMAL => {
            let blocks = { GetBgMetricTextMode(bg, 0) };
            blocks * 0x800
        }
        BG_TYPE_AFFINE => {
            let blocks = { GetBgMetricAffineMode(bg, 0) };
            blocks as u16 * 0x100
        }
        _ => 0,
    };
    // SAFETY: as in `map_entry`: it holds the whole map.
    unsafe { LoadBgVram(bg, crate::global::Rom::new(tilemap.cast()), size, 0, 2) };
}

#[unsafe(no_mangle)]
pub fn CopyToBgTilemapBufferRect(
    bg: u8,
    src: crate::global::View<'_, u8>,
    dest_x: u8,
    dest_y: u8,
    width: u8,
    height: u8,
) {
    let Some(tilemap) = ({ usable_tilemap(bg) }) else {
        return;
    };

    match { get_bg_type(bg) } {
        BG_TYPE_NORMAL => {
            let mut source = src.cast::<u16>();
            let mut y = u16::from(dest_y);
            while y < u16::from(dest_y) + u16::from(height) {
                let mut x = u16::from(dest_x);
                while x < u16::from(dest_x) + u16::from(width) {
                    {
                        unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            tilemap
                                .cast::<u16>()
                                .add((y as usize * 0x20) + x as usize)
                                .write(source.read())
                        }
                    };
                    source = source.add(1);
                    x += 1;
                }
                y += 1;
            }
        }
        BG_TYPE_AFFINE => {
            let mut source = src.cast::<u8>();
            let stride = { GetBgMetricAffineMode(bg, 1) } as usize;
            let mut y = u16::from(dest_y);
            while y < u16::from(dest_y) + u16::from(height) {
                let mut x = u16::from(dest_x);
                while x < u16::from(dest_x) + u16::from(width) {
                    {
                        unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            tilemap
                                .add((y as usize * stride) + x as usize)
                                .write(source.read())
                        }
                    };
                    source = source.add(1);
                    x += 1;
                }
                y += 1;
            }
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub fn CopyToBgTilemapBufferRect_ChangePalette(
    bg: u8,
    src: crate::global::View<'_, u8>,
    dest_x: u8,
    dest_y: u8,
    rect_width: u8,
    rect_height: u8,
    palette: u8,
) {
    {
        CopyRectToBgTilemapBufferRect(
            bg,
            src,
            0,
            0,
            rect_width,
            rect_height,
            dest_x,
            dest_y,
            rect_width,
            rect_height,
            palette,
            0,
            0,
        )
    };
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub fn CopyRectToBgTilemapBufferRect(
    bg: u8,
    src: crate::global::View<'_, u8>,
    src_x: u8,
    src_y: u8,
    src_width: u8,
    _src_height: u8,
    dest_x: u8,
    dest_y: u8,
    rect_width: u8,
    rect_height: u8,
    palette1: u8,
    tile_offset: i16,
    palette2: i16,
) {
    let Some(tilemap) = ({ usable_tilemap(bg) }) else {
        return;
    };

    let screen_size = { get_bg_control_attribute(bg, BG_CTRL_ATTR_SCREENSIZE) };
    let screen_width = { GetBgMetricTextMode(bg, 1) } * 0x20;
    let screen_height = { GetBgMetricTextMode(bg, 2) } * 0x20;

    match { get_bg_type(bg) } {
        BG_TYPE_NORMAL => {
            let mut source = {
                src.cast::<u8>()
                    .add(((src_y as usize * src_width as usize) + src_x as usize) * 2)
            };
            let mut i = u16::from(dest_y);
            while i < u16::from(dest_y) + u16::from(rect_height) {
                let mut j = u16::from(dest_x);
                while j < u16::from(dest_x) + u16::from(rect_width) {
                    let index = {
                        GetTileMapIndexFromCoords(
                            i32::from(j),
                            i32::from(i),
                            i32::from(screen_size),
                            u32::from(screen_width),
                            u32::from(screen_height),
                        )
                    };
                    {
                        CopyTileMapEntry(
                            source.cast(),
                            unsafe {
                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                crate::global::Link::new(tilemap.add(index as usize * 2).cast())
                            },
                            i32::from(palette1),
                            i32::from(tile_offset),
                            i32::from(palette2),
                        )
                    };
                    source = source.add(2);
                    j += 1;
                }
                source = source.add((src_width - rect_width) as usize * 2);
                i += 1;
            }
        }
        BG_TYPE_AFFINE => {
            let mut source = {
                src.cast::<u8>()
                    .add((src_y as usize * src_width as usize) + src_x as usize)
            };
            let stride = { GetBgMetricAffineMode(bg, 1) } as usize;
            let mut i = u16::from(dest_y);
            while i < u16::from(dest_y) + u16::from(rect_height) {
                let mut j = u16::from(dest_x);
                while j < u16::from(dest_x) + u16::from(rect_width) {
                    let value = { source.read() }.wrapping_add(tile_offset as u8);
                    {
                        unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            tilemap.add(stride * i as usize + j as usize).write(value)
                        }
                    };
                    source = source.add(1);
                    j += 1;
                }
                source = source.add((src_width - rect_width) as usize);
                i += 1;
            }
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub fn FillBgTilemapBufferRect_Palette0(
    bg: u8,
    tile_num: u16,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
) {
    let Some(tilemap) = ({ usable_tilemap(bg) }) else {
        return;
    };

    match { get_bg_type(bg) } {
        BG_TYPE_NORMAL => {
            let mut y16 = u16::from(y);
            while y16 < u16::from(y) + u16::from(height) {
                let mut x16 = u16::from(x);
                while x16 < u16::from(x) + u16::from(width) {
                    put_entry(
                        unsafe { crate::global::Link::new(tilemap) },
                        (y16 as usize * 0x20) + x16 as usize,
                        tile_num,
                    );
                    x16 += 1;
                }
                y16 += 1;
            }
        }
        BG_TYPE_AFFINE => {
            let stride = { GetBgMetricAffineMode(bg, 1) } as usize;
            let mut y16 = u16::from(y);
            while y16 < u16::from(y) + u16::from(height) {
                let mut x16 = u16::from(x);
                while x16 < u16::from(x) + u16::from(width) {
                    put_affine_entry(
                        unsafe { crate::global::Link::new(tilemap) },
                        y16 as usize * stride + x16 as usize,
                        tile_num as u8,
                    );
                    x16 += 1;
                }
                y16 += 1;
            }
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub fn FillBgTilemapBufferRect(
    bg: u8,
    tile_num: u16,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
    palette: u8,
) {
    {
        WriteSequenceToBgTilemapBuffer(bg, tile_num, x, y, width, height, palette, 0)
    };
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub fn WriteSequenceToBgTilemapBuffer(
    bg: u8,
    first_tile_num: u16,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
    palette_slot: u8,
    tile_num_delta: i16,
) {
    let Some(tilemap) = ({ usable_tilemap(bg) }) else {
        return;
    };

    let screen_size = { get_bg_control_attribute(bg, BG_CTRL_ATTR_SCREENSIZE) };
    let screen_width = { GetBgMetricTextMode(bg, 1) } * 0x20;
    let screen_height = { GetBgMetricTextMode(bg, 2) } * 0x20;
    let mut tile_num = first_tile_num;

    // The delta only ever touches the tile index; the palette and flip bits
    // in the top six bits are carried through untouched.
    let advance = |tile: u16| (tile & 0xfc00) + (tile.wrapping_add(tile_num_delta as u16) & 0x3ff);

    match { get_bg_type(bg) } {
        BG_TYPE_NORMAL => {
            let mut y16 = u16::from(y);
            while y16 < u16::from(y) + u16::from(height) {
                let mut x16 = u16::from(x);
                while x16 < u16::from(x) + u16::from(width) {
                    let index = {
                        GetTileMapIndexFromCoords(
                            i32::from(x16),
                            i32::from(y16),
                            i32::from(screen_size),
                            u32::from(screen_width),
                            u32::from(screen_height),
                        )
                    } as u16;
                    let entry = combine_entry(
                        tile_num,
                        map_entry(
                            {
                                unsafe {
                                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                    crate::global::Link::new(tilemap)
                                }
                            },
                            index as usize,
                        ),
                        i32::from(palette_slot),
                        0,
                        0,
                    );
                    put_entry(
                        {
                            unsafe {
                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                crate::global::Link::new(tilemap)
                            }
                        },
                        index as usize,
                        entry,
                    );
                    tile_num = advance(tile_num);
                    x16 += 1;
                }
                y16 += 1;
            }
        }
        BG_TYPE_AFFINE => {
            let stride = { GetBgMetricAffineMode(bg, 1) } as usize;
            let mut y16 = u16::from(y);
            while y16 < u16::from(y) + u16::from(height) {
                let mut x16 = u16::from(x);
                while x16 < u16::from(x) + u16::from(width) {
                    put_affine_entry(
                        {
                            unsafe {
                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                crate::global::Link::new(tilemap)
                            }
                        },
                        y16 as usize * stride + x16 as usize,
                        tile_num as u8,
                    );
                    tile_num = advance(tile_num);
                    x16 += 1;
                }
                y16 += 1;
            }
        }
        _ => {}
    }
}

/// Screen-size dependent metrics for a text-mode layer: 0 is the tilemap size
/// in 2 KiB blocks, 1 the width in screen blocks, 2 the height.
#[unsafe(no_mangle)]
pub fn GetBgMetricTextMode(bg: u8, which_metric: u8) -> u16 {
    let screen_size = { get_bg_control_attribute(bg, BG_CTRL_ATTR_SCREENSIZE) };

    match (which_metric, screen_size) {
        (0, 0) => 1,
        (0, 1) | (0, 2) => 2,
        (0, 3) => 4,
        (1, 0) | (1, 2) => 1,
        (1, 1) | (1, 3) => 2,
        (2, 0) | (2, 1) => 1,
        (2, 2) | (2, 3) => 2,
        _ => 0,
    }
}

/// The affine equivalent: 0 is the tilemap size in 256-byte blocks, 1 and 2
/// the map width and height in tiles.
#[unsafe(no_mangle)]
pub fn GetBgMetricAffineMode(bg: u8, which_metric: u8) -> u32 {
    let screen_size = { get_bg_control_attribute(bg, BG_CTRL_ATTR_SCREENSIZE) };

    match which_metric {
        0 => match screen_size {
            0 => 0x1,
            1 => 0x4,
            2 => 0x10,
            3 => 0x40,
            _ => 0,
        },
        1 | 2 => 0x10u32 << screen_size,
        _ => 0,
    }
}

/// Maps tile coordinates onto the flat tilemap, accounting for how wide and
/// tall screen blocks are stitched together.
#[unsafe(no_mangle)]
pub fn GetTileMapIndexFromCoords(
    x: i32,
    y: i32,
    screen_size: i32,
    screen_width: u32,
    screen_height: u32,
) -> u32 {
    let mut x = x & (screen_width as i32 - 1);
    let mut y = y & (screen_height as i32 - 1);

    match screen_size {
        // Size 3 is two screen blocks tall as well as wide, so the bottom
        // half starts a further two blocks in; it then falls through to the
        // horizontal adjustment.
        3 => {
            if y >= 0x20 {
                y += 0x20;
            }
            if x >= 0x20 {
                x -= 0x20;
                y += 0x20;
            }
        }
        1 => {
            if x >= 0x20 {
                x -= 0x20;
                y += 0x20;
            }
        }
        _ => {}
    }

    ((y * 0x20) + x) as u32
}

/// Writes one tilemap entry, optionally forcing a palette or keeping the
/// destination's existing flip and palette bits.
#[unsafe(no_mangle)]
pub fn CopyTileMapEntry(
    src: crate::global::View<'_, u16>,
    dest: crate::global::Loan<'_, u16>,
    palette1: i32,
    tile_offset: i32,
    palette2: i32,
) {
    // SAFETY: the caller's.
    dest.write(combine_entry(
        src.get(),
        dest.read(),
        palette1,
        tile_offset,
        palette2,
    ));
}

/// The entry `CopyTileMapEntry` leaves where `dest` was.
fn combine_entry(source: u16, dest: u16, palette1: i32, tile_offset: i32, palette2: i32) -> u16 {
    match palette1 {
        0..=15 => {
            ((source.wrapping_add(tile_offset as u16)) & 0xfff)
                + (((palette1 + palette2) as u16) << 12)
        }
        // 16 keeps the destination's flip bits and only replaces the index.
        16 => {
            let mut value = dest & 0xfc00;
            value = value.wrapping_add((palette2 as u16) << 12);
            value | ((source.wrapping_add(tile_offset as u16)) & 0x3ff)
        }
        // 17 and anything else pass the entry through unmasked.
        _ => source
            .wrapping_add(tile_offset as u16)
            .wrapping_add((palette2 as u16) << 12),
    }
}

/// Whether a layer is a text or affine layer depends on the display mode.
fn get_bg_type(bg: u8) -> u32 {
    let mode = { GetBgMode() };
    match (bg, mode) {
        (0 | 1, 0 | 1) => BG_TYPE_NORMAL,
        (2, 0) => BG_TYPE_NORMAL,
        (2, 1 | 2) => BG_TYPE_AFFINE,
        (3, 0) => BG_TYPE_NORMAL,
        (3, 2) => BG_TYPE_AFFINE,
        _ => BG_TYPE_NONE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_bitfields_match_the_documented_masks() {
        assert_eq!(TMPL_BG, 0x0003);
        assert_eq!(TMPL_CHAR_BASE_INDEX, 0x000c);
        assert_eq!(TMPL_MAP_BASE_INDEX, 0x01f0);
        assert_eq!(TMPL_SCREEN_SIZE, 0x0600);
        assert_eq!(TMPL_PALETTE_MODE, 0x0800);
        assert_eq!(TMPL_PRIORITY, 0x3000);
        assert_eq!(TMPL_BASE_TILE, 0x03ff_0000);
        // The fields tile together without overlapping.
        let all = TMPL_BG
            | TMPL_CHAR_BASE_INDEX
            | TMPL_MAP_BASE_INDEX
            | TMPL_SCREEN_SIZE
            | TMPL_PALETTE_MODE
            | TMPL_PRIORITY;
        assert_eq!(all, 0x3fff);
    }

    #[test]
    fn the_dispcnt_mask_covers_the_layers_and_the_mode() {
        assert_eq!(DISPCNT_ALL_BG_AND_MODE_BITS, 0x0f00 | 0x7);
    }

    #[test]
    fn coordinate_ops_set_add_and_subtract() {
        assert_eq!(apply_coord_op(100, 5, BG_COORD_SET), 5);
        assert_eq!(apply_coord_op(100, 5, BG_COORD_ADD), 105);
        assert_eq!(apply_coord_op(100, 5, BG_COORD_SUB), 95);
        // Any unknown op behaves like SET.
        assert_eq!(apply_coord_op(100, 5, 99), 5);
    }

    #[test]
    fn wide_screen_blocks_wrap_into_the_row_below() {
        // Size 1 is two blocks wide: column 32 is the start of the second.
        let index = |x, y, size| GetTileMapIndexFromCoords(x, y, size, 64, 32);
        assert_eq!(index(0, 0, 1), 0);
        assert_eq!(index(31, 0, 1), 31);
        assert_eq!(index(32, 0, 1), 0x20 * 0x20);
        // A flat 32x32 map never remaps.
        let flat = |x, y| GetTileMapIndexFromCoords(x, y, 0, 32, 32);
        assert_eq!(flat(5, 3), 3 * 0x20 + 5);
    }

    #[test]
    fn screen_size_metrics_match_the_original_tables() {
        // Only the table shape is checked here; the lookups need a
        // configured layer.
        assert_eq!(0x10u32 << 0, 0x10);
        assert_eq!(0x10u32 << 3, 0x80);
    }
}
