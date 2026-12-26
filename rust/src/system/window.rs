//! Windows: rectangular tile regions with their own off-screen pixel buffer.
//!
//! A window owns a `WindowTemplate` (where it sits on a background and which
//! tiles it occupies) plus a `tileData` buffer that text and graphics are
//! drawn into before being pushed to VRAM.

#![allow(dangerous_implicit_autorefs)]

use crate::blit::{
    BlitBitmapRect4Bit, BlitBitmapRect4BitTo8Bit, FillBitmapRect4Bit, FillBitmapRect8Bit,
};
use crate::c::CArray;
use crate::ffi::{Alloc, AllocZeroed, CpuSet, Free};
use crate::gl;
use crate::global::{Global, Ref};
use crate::types::{Window, WindowTemplate};

pub const WINDOWS_MAX: usize = 32;
pub const NUM_BACKGROUNDS: usize = 4;
pub const WINDOW_NONE: u8 = 0xff;

const BG_ATTR_METRIC: u8 = 8;
const BG_ATTR_BASETILE: u8 = 10;

const COPYWIN_MAP: u8 = 1;
const COPYWIN_GFX: u8 = 2;
const COPYWIN_FULL: u8 = 3;

const WINDOW_BG: u8 = 0;
const WINDOW_TILEMAP_LEFT: u8 = 1;
const WINDOW_TILEMAP_TOP: u8 = 2;
const WINDOW_WIDTH: u8 = 3;
const WINDOW_HEIGHT: u8 = 4;
const WINDOW_PALETTE_NUM: u8 = 5;
const WINDOW_BASE_BLOCK: u8 = 6;
const WINDOW_TILE_DATA: u8 = 7;

/// Offsets inside the embedded `WindowTemplate`.
const TMPL_BG: usize = 0;
const TMPL_TILEMAP_LEFT: usize = 1;
const TMPL_TILEMAP_TOP: usize = 2;
const TMPL_WIDTH: usize = 3;
const TMPL_HEIGHT: usize = 4;
const TMPL_PALETTE_NUM: usize = 5;

/// A 4bpp tile is 32 bytes, an 8bpp tile 64.
const TILE_SIZE_4BPP: usize = 32;
const TILE_SIZE_8BPP: usize = 64;

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gWindows: Global<CArray<Window, WINDOWS_MAX>> = Global::new(crate::c::zeroed());

/// `sDummyWindowTemplate`
const NO_WINDOW: WindowTemplate = WindowTemplate {
    bg: 0xff,
    tilemapLeft: 0,
    tilemapTop: 0,
    width: 0,
    height: 0,
    paletteNum: 0,
    baseBlock: 0,
};

/// Set to 0 and never changed.
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gTransparentTileNumber: crate::global::Global<u8> = crate::global::Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gWindowBgTilemapBuffers: crate::global::Global<[*mut u8; NUM_BACKGROUNDS]> =
    crate::global::Global::new([core::ptr::null_mut(); NUM_BACKGROUNDS]);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static WINDOW_PTR: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static WINDOW_SIZE_8BIT: crate::global::Global<u16> = crate::global::Global::new(0);

use crate::bg::{
    BgTileAllocOp, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect, GetBgAttribute,
    GetBgTilemapBuffer, LoadBgTiles, SetBgTilemapBuffer, WriteSequenceToBgTilemapBuffer,
    gWindowTileAutoAllocEnabled,
};

/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::View<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    {
        crate::c::LZ77UnCompWram(a0.cast(), a1.cast());
    }
}

/// The buffer slot for a background is either NULL, a real allocation, or the
/// address of this function used purely as a "do not free me" marker. That is
/// what the original does, oddly enough.
fn dummy_window_bg_tilemap() {}

fn dummy_window_bg_tilemap_8bit() {}

#[inline]
fn dummy_marker() -> crate::global::Link<u8> {
    unsafe {
        // SAFETY: only compared, never read.
        crate::global::Link::new(dummy_window_bg_tilemap as *const () as *mut u8)
    }
}

#[inline]
fn dummy_marker_8bit() -> crate::global::Link<u8> {
    unsafe {
        // SAFETY: only compared, never read.
        crate::global::Link::new(dummy_window_bg_tilemap_8bit as *const () as *mut u8)
    }
}

fn window(window_id: u8) -> Ref<Window> {
    gl!(&gWindows[window_id])
}

fn tmpl_u8(window_id: u8, field: usize) -> u8 {
    let t = gl!(gWindows[window_id].window);
    match field {
        TMPL_BG => t.bg,
        TMPL_TILEMAP_LEFT => t.tilemapLeft,
        TMPL_TILEMAP_TOP => t.tilemapTop,
        TMPL_WIDTH => t.width,
        TMPL_HEIGHT => t.height,
        _ => t.paletteNum,
    }
}

fn base_block(window_id: u8) -> u16 {
    gl!(gWindows[window_id].window.baseBlock)
}

fn set_base_block(window_id: u8, value: u16) {
    gl!(gWindows[window_id].window.baseBlock = value);
}

fn tile_data(window_id: u8) -> crate::global::Link<u8> {
    gl!(gWindows[window_id].tileData)
}

fn set_tile_data(window_id: u8, value: crate::global::Link<u8>) {
    gl!(gWindows[window_id].tileData = value);
}

/// `gWindows[windowId].window = sDummyWindowTemplate`, which is all zeroes
/// except for `bg = 0xFF`.
fn clear_template(window_id: u8) {
    gl!(gWindows[window_id].window = NO_WINDOW);
}

fn buffer(bg: usize) -> crate::global::Link<u8> {
    if bg < NUM_BACKGROUNDS {
        unsafe {
            // SAFETY: a global.
            crate::global::Link::new(gl!(gWindowBgTilemapBuffers[bg]))
        }
    } else {
        crate::global::Link::NULL
    }
}

fn set_buffer(bg: usize, value: crate::global::Loan<'_, u8>) {
    if bg < NUM_BACKGROUNDS {
        gl!(gWindowBgTilemapBuffers[bg] = value.ptr());
    }
}

fn auto_alloc_enabled() -> bool {
    gWindowTileAutoAllocEnabled.get() == 1
}

/// Allocates and zeroes the shared tilemap buffer for a background if it does
/// not have one yet. Returns false only when the allocation failed.
fn ensure_bg_tilemap_buffer(bg: usize, zeroed: bool) -> bool {
    if !{ buffer(bg) }.is_null() {
        return true;
    }

    let attribute = { GetBgAttribute(bg as u8, BG_ATTR_METRIC) };
    if attribute == 0xffff {
        return true;
    }

    let allocated = if zeroed {
        AllocZeroed(u32::from(attribute))
    } else {
        Alloc(u32::from(attribute))
    };
    if allocated.is_null() {
        return false;
    }

    // The original zeroes the block again by hand even after AllocZeroed.
    // SAFETY: the block just allocated, with that many bytes: the map of the
    // layer. It is freed when the last window goes, or by whoever ends the
    // screen, and the layer is set up anew after that.
    unsafe {
        core::ptr::write_bytes(allocated, 0, attribute as usize);
        SetBgTilemapBuffer(bg as u8, crate::global::Link::new(allocated));
    }
    set_buffer(bg, unsafe {
        // SAFETY: memory just taken from the heap.
        crate::global::Link::new(allocated)
    });
    true
}

#[unsafe(no_mangle)]
pub fn InitWindows(templates: crate::global::View<'_, WindowTemplate>) -> u16 {
    for i in 0..NUM_BACKGROUNDS {
        let existing = { GetBgTilemapBuffer(i as u8) };
        // A background that already has a buffer gets the marker so it is
        // never freed; otherwise the NULL is stored as-is.
        set_buffer(
            i,
            if existing.is_null() {
                existing
            } else {
                dummy_marker()
            },
        );
    }

    for i in 0..WINDOWS_MAX {
        {
            clear_template(i as u8)
        };
        {
            set_tile_data(i as u8, crate::global::Link::NULL)
        };
    }

    let mut i = 0usize;
    while i < WINDOWS_MAX {
        let template = &templates.at(i).get();
        let bg = template.bg;
        if bg == 0xff {
            break;
        }

        let width = template.width;
        let height = template.height;
        let tiles = i32::from(width) * i32::from(height);

        let mut allocated_base_block = 0i32;
        if auto_alloc_enabled() {
            allocated_base_block = BgTileAllocOp(i32::from(bg), 0, tiles, 0);
            if allocated_base_block == -1 {
                return 0;
            }
        }

        if !{ ensure_bg_tilemap_buffer(bg as usize, true) } {
            {
                FreeAllWindowBuffers()
            };
            return 0;
        }

        // SAFETY: from the heap.
        let pixels = {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(AllocZeroed(
                    (TILE_SIZE_4BPP as u32 * tiles as u32) as u16 as u32,
                ))
            }
        };
        if pixels.is_null() {
            {
                release_bg_buffer_if_unused(bg as usize, dummy_marker(), pixels)
            };
            return 0;
        }

        {
            set_tile_data(i as u8, pixels)
        };
        gl!((window(i as u8)).window = *template);

        if auto_alloc_enabled() {
            {
                set_base_block(i as u8, allocated_base_block as u16)
            };
            {
                BgTileAllocOp(i32::from(bg), allocated_base_block, tiles, 1)
            };
        }

        i += 1;
    }

    gTransparentTileNumber.set(0);
    1
}

/// On an allocation failure the original hands the background's buffer back
/// only when nothing else is using it, and stores the failed pointer into the
/// slot rather than a plain NULL.
fn release_bg_buffer_if_unused(
    bg: usize,
    marker: crate::global::Loan<'_, u8>,
    replacement: crate::global::Loan<'_, u8>,
) {
    if { active_windows_on_bg(bg as u8) } == 0 && { buffer(bg) } != marker {
        {
            Free((buffer(bg)).ptr())
        };
        {
            set_buffer(bg, replacement)
        };
    }
}

/// First slot whose background is 0xFF, or WINDOWS_MAX when all are taken.
fn first_free_window() -> usize {
    let mut win = 0usize;
    while win < WINDOWS_MAX {
        if { tmpl_u8(win as u8, TMPL_BG) } == 0xff {
            break;
        }
        win += 1;
    }
    win
}

#[unsafe(no_mangle)]
pub fn AddWindow(template: &WindowTemplate) -> u16 {
    let win = { first_free_window() };
    if win == WINDOWS_MAX {
        return u16::from(WINDOW_NONE);
    }

    let bg = template.bg;
    let width = template.width;
    let height = template.height;
    let tiles = i32::from(width) * i32::from(height);

    let mut allocated_base_block = 0i32;
    if auto_alloc_enabled() {
        allocated_base_block = BgTileAllocOp(i32::from(bg), 0, tiles, 0);
        if allocated_base_block == -1 {
            return u16::from(WINDOW_NONE);
        }
    }

    if !{ ensure_bg_tilemap_buffer(bg as usize, true) } {
        return u16::from(WINDOW_NONE);
    }

    // SAFETY: from the heap.
    let pixels = {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(AllocZeroed(
                (TILE_SIZE_4BPP as u32 * tiles as u32) as u16 as u32,
            ))
        }
    };
    if pixels.is_null() {
        {
            release_bg_buffer_if_unused(bg as usize, dummy_marker(), pixels)
        };
        return u16::from(WINDOW_NONE);
    }

    {
        set_tile_data(win as u8, pixels)
    };
    gl!((window(win as u8)).window = *template);

    if auto_alloc_enabled() {
        {
            set_base_block(win as u8, allocated_base_block as u16)
        };
        let width = { tmpl_u8(win as u8, TMPL_WIDTH) };
        let height = { tmpl_u8(win as u8, TMPL_HEIGHT) };
        BgTileAllocOp(
            i32::from(bg),
            allocated_base_block,
            i32::from(width) * i32::from(height),
            1,
        );
    }

    win as u16
}

#[unsafe(no_mangle)]
pub fn AddWindowWithoutTileMap(template: &WindowTemplate) -> i32 {
    let win = { first_free_window() };
    if win == WINDOWS_MAX {
        return i32::from(WINDOW_NONE);
    }

    let bg = template.bg;
    let width = template.width;
    let height = template.height;
    let tiles = i32::from(width) * i32::from(height);

    let mut allocated_base_block = 0i32;
    if auto_alloc_enabled() {
        allocated_base_block = BgTileAllocOp(i32::from(bg), 0, tiles, 0);
        if allocated_base_block == -1 {
            return i32::from(WINDOW_NONE);
        }
    }

    gl!((window(win as u8)).window = *template);

    if auto_alloc_enabled() {
        {
            set_base_block(win as u8, allocated_base_block as u16)
        };
        let width = { tmpl_u8(win as u8, TMPL_WIDTH) };
        let height = { tmpl_u8(win as u8, TMPL_HEIGHT) };
        BgTileAllocOp(
            i32::from(bg),
            allocated_base_block,
            i32::from(width) * i32::from(height),
            1,
        );
    }

    win as i32
}

#[unsafe(no_mangle)]
pub fn RemoveWindow(window_id: u8) {
    let bg = { tmpl_u8(window_id, TMPL_BG) };

    if auto_alloc_enabled() {
        let width = { tmpl_u8(window_id, TMPL_WIDTH) };
        let height = { tmpl_u8(window_id, TMPL_HEIGHT) };
        BgTileAllocOp(
            i32::from(bg),
            i32::from(base_block(window_id)),
            i32::from(width) * i32::from(height),
            2,
        );
    }

    {
        clear_template(window_id)
    };

    if { active_windows_on_bg(bg) } == 0 && { buffer(bg as usize) } != dummy_marker() {
        {
            Free((buffer(bg as usize)).ptr())
        };
        {
            set_buffer(bg as usize, crate::global::Link::NULL)
        };
    }

    if !{ tile_data(window_id) }.is_null() {
        {
            Free((tile_data(window_id)).ptr())
        };
        {
            set_tile_data(window_id, crate::global::Link::NULL)
        };
    }
}

#[unsafe(no_mangle)]
pub fn FreeAllWindowBuffers() {
    for i in 0..NUM_BACKGROUNDS {
        let pointer = { buffer(i) };
        if !pointer.is_null() && pointer != dummy_marker() {
            {
                Free(pointer.ptr())
            };
            {
                set_buffer(i, crate::global::Link::NULL)
            };
        }
    }

    for i in 0..WINDOWS_MAX {
        let pixels = { tile_data(i as u8) };
        if !pixels.is_null() {
            {
                Free(pixels.ptr())
            };
            {
                set_tile_data(i as u8, crate::global::Link::NULL)
            };
        }
    }
}

#[unsafe(no_mangle)]
pub fn CopyWindowToVram(window_id: u8, mode: u8) {
    let bg = { tmpl_u8(window_id, TMPL_BG) };
    let width = { tmpl_u8(window_id, TMPL_WIDTH) };
    let height = { tmpl_u8(window_id, TMPL_HEIGHT) };
    let size = (TILE_SIZE_4BPP as u32 * u32::from(width) * u32::from(height)) as u16;

    if mode == COPYWIN_GFX || mode == COPYWIN_FULL {
        // SAFETY: the window\'s own pixels, `size` bytes of them.
        LoadBgTiles(
            bg,
            tile_data(window_id).rom().cast(),
            size,
            base_block(window_id),
        );
    }
    if mode == COPYWIN_MAP || mode == COPYWIN_FULL {
        {
            CopyBgTilemapBufferToVram(bg)
        };
    }
}

#[unsafe(no_mangle)]
pub fn CopyWindowRectToVram(window_id: u32, mode: u32, x: u32, y: u32, w: u32, h: u32) {
    if w == 0 || h == 0 {
        return;
    }

    let window_id = window_id as u8;
    let bg = { tmpl_u8(window_id, TMPL_BG) };
    let width = u32::from(tmpl_u8(window_id, TMPL_WIDTH));

    // Tiles from (x, y) to the end of the rectangle's last row.
    let rect_size = (((h - 1) * width) + (width - x) - (width - (x + w))) * TILE_SIZE_4BPP as u32;
    let rect_pos = (y * width) + x;

    let mode = mode as u8;
    if mode == COPYWIN_GFX || mode == COPYWIN_FULL {
        // SAFETY: the rectangle's pixels, in the window's.
        LoadBgTiles(
            bg,
            tile_data(window_id)
                .add(rect_pos as usize * TILE_SIZE_4BPP)
                .rom()
                .cast(),
            rect_size as u16,
            base_block(window_id).wrapping_add(rect_pos as u16),
        );
    }
    if mode == COPYWIN_MAP || mode == COPYWIN_FULL {
        {
            CopyBgTilemapBufferToVram(bg)
        };
    }
}

#[unsafe(no_mangle)]
pub fn PutWindowTilemap(window_id: u8) {
    let bg = { tmpl_u8(window_id, TMPL_BG) };
    {
        WriteSequenceToBgTilemapBuffer(
            bg,
            GetBgAttribute(bg, BG_ATTR_BASETILE).wrapping_add(base_block(window_id)),
            tmpl_u8(window_id, TMPL_TILEMAP_LEFT),
            tmpl_u8(window_id, TMPL_TILEMAP_TOP),
            tmpl_u8(window_id, TMPL_WIDTH),
            tmpl_u8(window_id, TMPL_HEIGHT),
            tmpl_u8(window_id, TMPL_PALETTE_NUM),
            1,
        )
    };
}

/// Writes `height` single-row runs, stepping one window row of tiles each
/// time, so a sub-rectangle of the window lands in the right tilemap cells.
fn put_window_rect(window_id: u8, x: u8, y: u8, width: u8, height: u8, palette: u8) {
    let bg = { tmpl_u8(window_id, TMPL_BG) };
    let window_width = { tmpl_u8(window_id, TMPL_WIDTH) };
    let mut current_row = { base_block(window_id) }
        .wrapping_add(u16::from(y) * u16::from(window_width))
        .wrapping_add(u16::from(x))
        .wrapping_add(GetBgAttribute(bg, BG_ATTR_BASETILE));

    let mut i = 0u8;
    while i < height {
        {
            WriteSequenceToBgTilemapBuffer(
                bg,
                current_row,
                tmpl_u8(window_id, TMPL_TILEMAP_LEFT).wrapping_add(x),
                tmpl_u8(window_id, TMPL_TILEMAP_TOP)
                    .wrapping_add(y)
                    .wrapping_add(i),
                width,
                1,
                palette,
                1,
            )
        };
        current_row = current_row.wrapping_add(u16::from(window_width));
        i += 1;
    }
}

#[unsafe(no_mangle)]
pub fn PutWindowRectTilemapOverridePalette(
    window_id: u8,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
    palette: u8,
) {
    {
        put_window_rect(window_id, x, y, width, height, palette)
    };
}

#[unsafe(no_mangle)]
pub fn PutWindowRectTilemap(window_id: u8, x: u8, y: u8, width: u8, height: u8) {
    let palette = { tmpl_u8(window_id, TMPL_PALETTE_NUM) };
    {
        put_window_rect(window_id, x, y, width, height, palette)
    };
}

/// Fills the window's tilemap cells with the transparent tile.
#[unsafe(no_mangle)]
pub fn ClearWindowTilemap(window_id: u8) {
    {
        FillBgTilemapBufferRect(
            tmpl_u8(window_id, TMPL_BG),
            u16::from(gTransparentTileNumber.get()),
            tmpl_u8(window_id, TMPL_TILEMAP_LEFT),
            tmpl_u8(window_id, TMPL_TILEMAP_TOP),
            tmpl_u8(window_id, TMPL_WIDTH),
            tmpl_u8(window_id, TMPL_HEIGHT),
            tmpl_u8(window_id, TMPL_PALETTE_NUM),
        )
    };
}

/// Builds the eight-byte ARM `struct Bitmap` the blit routines expect.
/// A Rust struct would put the size fields at the wrong offset on a host with
/// eight-byte pointers.
#[repr(C, align(4))]
struct BitmapArm([u8; 8]);

impl BitmapArm {
    fn new(pixels: crate::global::Loan<'_, u8>, width: u16, height: u16) -> Self {
        let mut bytes = [0u8; 8];
        bytes[0..4].copy_from_slice(&(pixels.ptr() as usize as u32).to_le_bytes());
        bytes[4..6].copy_from_slice(&width.to_le_bytes());
        bytes[6..8].copy_from_slice(&height.to_le_bytes());
        Self(bytes)
    }

    #[inline]
    fn as_ptr(&self) -> crate::global::Rom<u8> {
        // SAFETY: the bitmap's own bytes; callers use it while it lives.
        unsafe { crate::global::Rom::new(self.0.as_ptr()) }
    }

    #[inline]
    fn as_mut_ptr(&mut self) -> crate::global::Link<u8> {
        unsafe { crate::global::Link::new(self.0.as_mut_ptr()) }
    }
}

/// The window's pixel buffer seen as a bitmap, eight pixels per tile.
fn window_bitmap(window_id: u8) -> BitmapArm {
    BitmapArm::new(
        tile_data(window_id),
        8 * u16::from(tmpl_u8(window_id, TMPL_WIDTH)),
        8 * u16::from(tmpl_u8(window_id, TMPL_HEIGHT)),
    )
}

#[unsafe(no_mangle)]
pub fn BlitBitmapToWindow(
    window_id: u8,
    pixels: crate::global::View<'_, u8>,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
) {
    {
        BlitBitmapRectToWindow(
            window_id,
            pixels,
            0,
            0,
            width,
            height as i32,
            x,
            y,
            width,
            height,
        )
    };
}

#[unsafe(no_mangle)]
pub fn BlitBitmapRectToWindow(
    window_id: u8,
    pixels: crate::global::View<'_, u8>,
    src_x: u16,
    src_y: u16,
    src_width: u16,
    src_height: i32,
    dest_x: u16,
    dest_y: u16,
    rect_width: u16,
    rect_height: u16,
) {
    let source = BitmapArm::new(pixels.link(), src_width, src_height as u16);
    let mut destination = { window_bitmap(window_id) };

    {
        BlitBitmapRect4Bit(
            source.as_ptr(),
            {
                /* SAFETY: a local, which `BlitBitmapRect4Bit` doesn't keep. */
                destination.as_mut_ptr()
            },
            src_x,
            src_y,
            dest_x,
            dest_y,
            rect_width,
            rect_height,
            0,
        )
    };
}

#[unsafe(no_mangle)]
pub fn FillWindowPixelRect(window_id: u8, fill_value: u8, x: u16, y: u16, width: u16, height: u16) {
    let mut rect = { window_bitmap(window_id) };
    // SAFETY: the window\'s own pixels; the rectangle is clipped to them.
    FillBitmapRect4Bit(
        {
            /* SAFETY: a local, which `FillBitmapRect4Bit` doesn't keep. */
            rect.as_mut_ptr()
        },
        x,
        y,
        width,
        height,
        fill_value,
    );
}

#[unsafe(no_mangle)]
pub fn CopyToWindowPixelBuffer(
    window_id: u8,
    src: crate::global::View<'_, u8>,
    size: u16,
    tile_offset: u16,
) {
    let dest = { tile_data(window_id).add(TILE_SIZE_4BPP * tile_offset as usize) };
    if size != 0 {
        // CpuCopy16: halfword units, no fixed source.
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                CpuSet(
                    src.as_ptr().cast(),
                    dest.ptr().cast(),
                    u32::from(size) / 2 & 0x1f_ffff,
                )
            }
        };
    } else {
        {
            LZ77UnCompWram(src.cast(), dest.cast())
        };
    }
}

/// Sets every pixel in the window to `fillValue`.
#[unsafe(no_mangle)]
pub fn FillWindowPixelBuffer(window_id: u8, fill_value: u8) {
    let width = { tmpl_u8(window_id, TMPL_WIDTH) };
    let height = { tmpl_u8(window_id, TMPL_HEIGHT) };
    let size = TILE_SIZE_4BPP * usize::from(width) * usize::from(height);

    // CpuFastFill8 from a fixed word of four copies of the fill value.
    let word = u32::from_ne_bytes([fill_value; 4]);
    // SAFETY: the window's own pixels, `size` bytes of them.
    unsafe {
        crate::ffi::CpuFastSet(
            (&raw const word).cast(),
            tile_data(window_id).ptr().cast(),
            0x0100_0000 | (size as u32 / 4 & 0x1f_ffff),
        )
    };
}

#[unsafe(no_mangle)]
pub fn ScrollWindow(window_id: u8, direction: u8, distance: u8, fill_value: u8) {
    let width = u32::from(tmpl_u8(window_id, TMPL_WIDTH));
    let height = u32::from(tmpl_u8(window_id, TMPL_HEIGHT));
    let fill_word = u32::from_ne_bytes([fill_value; 4]);
    let size = (height * width * TILE_SIZE_4BPP as u32) as i32;
    let base = { tile_data(window_id) };
    // SAFETY (for all below): offsets are below `size`, the window's pixels.

    // Rows are four bytes and tiles are eight rows, so a scroll by `distance`
    // rows means reading from a row `distance` further on, which crosses into
    // the next tile every eight rows. That is what the width multiply does.
    let source_offset = |i: i32, distance_loop: u32| -> i32 {
        i + (((width * (distance_loop & !7)) | (distance_loop & 7)) * 4) as i32
    };

    match direction {
        0 => {
            let mut i = 0i32;
            while i < size {
                let mut distance_loop = u32::from(distance);
                let mut row = 0i32;
                while row < TILE_SIZE_4BPP as i32 {
                    let dest = i + row;
                    let src = source_offset(i, distance_loop);
                    let value = if src < size {
                        unsafe { base.ptr().offset(src as isize).cast::<u32>().read() }
                    } else {
                        fill_word
                    };
                    unsafe { base.ptr().offset(dest as isize).cast::<u32>().write(value) };
                    distance_loop += 1;
                    row += 4;
                }
                i += TILE_SIZE_4BPP as i32;
            }
        }
        1 => {
            // Upward scrolling walks the buffer backwards from the last row.
            let base = unsafe { base.ptr().offset((size - 4) as isize) };
            let mut i = 0i32;
            while i < size {
                let mut distance_loop = u32::from(distance);
                let mut row = 0i32;
                while row < TILE_SIZE_4BPP as i32 {
                    let dest = i + row;
                    let src = source_offset(i, distance_loop);
                    let value = if src < size {
                        unsafe { base.offset(-(src as isize)).cast::<u32>().read() }
                    } else {
                        fill_word
                    };
                    unsafe { base.offset(-(dest as isize)).cast::<u32>().write(value) };
                    distance_loop += 1;
                    row += 4;
                }
                i += TILE_SIZE_4BPP as i32;
            }
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub fn CallWindowFunction(window_id: u8, func: fn(u8, u8, u8, u8, u8, u8)) {
    {
        func(
            tmpl_u8(window_id, TMPL_BG),
            tmpl_u8(window_id, TMPL_TILEMAP_LEFT),
            tmpl_u8(window_id, TMPL_TILEMAP_TOP),
            tmpl_u8(window_id, TMPL_WIDTH),
            tmpl_u8(window_id, TMPL_HEIGHT),
            tmpl_u8(window_id, TMPL_PALETTE_NUM),
        )
    };
}

#[unsafe(no_mangle)]
/// Relies on:
///
/// A new `WINDOW_TILE_DATA` must have room for the window's pixels.
pub fn SetWindowAttribute(window_id: u8, attribute_id: u8, value: u32) -> u8 {
    match attribute_id {
        WINDOW_TILEMAP_LEFT => {
            gl!((window(window_id)).window.tilemapLeft = value as u8);
            0
        }
        WINDOW_TILEMAP_TOP => {
            gl!((window(window_id)).window.tilemapTop = value as u8);
            0
        }
        WINDOW_PALETTE_NUM => {
            gl!((window(window_id)).window.paletteNum = value as u8);
            0
        }
        WINDOW_BASE_BLOCK => {
            {
                set_base_block(window_id, value as u16)
            };
            0
        }
        WINDOW_TILE_DATA => {
            {
                set_tile_data(window_id, {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(value as usize as *mut u8)
                    }
                })
            };
            1
        }
        // WINDOW_BG, WINDOW_WIDTH and WINDOW_HEIGHT are deliberately
        // read-only: changing them would invalidate the allocation.
        _ => 1,
    }
}

#[unsafe(no_mangle)]
pub fn GetWindowAttribute(window_id: u8, attribute_id: u8) -> u32 {
    match attribute_id {
        WINDOW_BG => u32::from(tmpl_u8(window_id, TMPL_BG)),
        WINDOW_TILEMAP_LEFT => u32::from(tmpl_u8(window_id, TMPL_TILEMAP_LEFT)),
        WINDOW_TILEMAP_TOP => u32::from(tmpl_u8(window_id, TMPL_TILEMAP_TOP)),
        WINDOW_WIDTH => u32::from(tmpl_u8(window_id, TMPL_WIDTH)),
        WINDOW_HEIGHT => u32::from(tmpl_u8(window_id, TMPL_HEIGHT)),
        WINDOW_PALETTE_NUM => u32::from(tmpl_u8(window_id, TMPL_PALETTE_NUM)),
        WINDOW_BASE_BLOCK => u32::from(base_block(window_id)),
        WINDOW_TILE_DATA => {
            let pixels = { tile_data(window_id) };
            pixels.ptr() as usize as u32
        }
        _ => 0,
    }
}

/// Counts windows assigned to a background. Both the 4bpp and 8bpp variants
/// in the original are identical; only their dummy markers differ.
fn active_windows_on_bg(bg_id: u8) -> u8 {
    let mut count = 0u8;
    for i in 0..WINDOWS_MAX {
        if { tmpl_u8(i as u8, TMPL_BG) } == bg_id {
            count += 1;
        }
    }
    count
}

#[unsafe(no_mangle)]
pub fn AddWindow8Bit(template: &WindowTemplate) -> u16 {
    let win = { first_free_window() };
    if win == WINDOWS_MAX {
        return u16::from(WINDOW_NONE);
    }

    let bg = template.bg;
    if !{ ensure_bg_tilemap_buffer(bg as usize, false) } {
        return u16::from(WINDOW_NONE);
    }

    let width = template.width;
    let height = template.height;
    let bytes = (TILE_SIZE_8BPP as u32 * u32::from(width) * u32::from(height)) as u16 as u32;
    // SAFETY: from the heap.
    let pixels = {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(Alloc(bytes))
        }
    };

    if pixels.is_null() {
        // Unlike the 4bpp path this one stores a plain NULL back.
        if { active_windows_on_bg(bg) } == 0 && { buffer(bg as usize) } != dummy_marker_8bit() {
            {
                Free((buffer(bg as usize)).ptr())
            };
            {
                set_buffer(bg as usize, crate::global::Link::NULL)
            };
        }
        return u16::from(WINDOW_NONE);
    }

    {
        set_tile_data(win as u8, pixels)
    };
    gl!((window(win as u8)).window = *template);
    win as u16
}

#[unsafe(no_mangle)]
pub fn FillWindowPixelBuffer8Bit(window_id: u8, fill_value: u8) {
    let width = { tmpl_u8(window_id, TMPL_WIDTH) };
    let height = { tmpl_u8(window_id, TMPL_HEIGHT) };
    let size = (TILE_SIZE_8BPP as u32 * u32::from(width) * u32::from(height)) as u16;

    let pixels = { tile_data(window_id) };
    let mut i = 0u32;
    while i < u32::from(size) {
        // SAFETY: the window's own pixels, `size` bytes of them.
        {
            *pixels.at(i as usize) = fill_value
        };
        i += 1;
    }
}

#[unsafe(no_mangle)]
pub fn FillWindowPixelRect8Bit(
    window_id: u8,
    fill_value: u8,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
) {
    let mut rect = { window_bitmap(window_id) };
    // SAFETY: the window\'s own pixels; the rectangle is clipped to them.
    FillBitmapRect8Bit(
        {
            /* SAFETY: a local, which `FillBitmapRect8Bit` doesn't keep. */
            rect.as_mut_ptr()
        },
        x,
        y,
        width,
        height,
        fill_value,
    );
}

#[unsafe(no_mangle)]
pub fn BlitBitmapRectToWindow4BitTo8Bit(
    window_id: u8,
    pixels: crate::global::View<'_, u8>,
    src_x: u16,
    src_y: u16,
    src_width: u16,
    src_height: i32,
    dest_x: u16,
    dest_y: u16,
    rect_width: u16,
    rect_height: u16,
    palette_num: u8,
) {
    let source = BitmapArm::new(pixels.link(), src_width, src_height as u16);
    let mut destination = { window_bitmap(window_id) };

    {
        BlitBitmapRect4BitTo8Bit(
            source.as_ptr(),
            {
                /* SAFETY: a local, which `BlitBitmapRect4BitTo8Bit` doesn't keep. */
                destination.as_mut_ptr()
            },
            src_x,
            src_y,
            dest_x,
            dest_y,
            rect_width,
            rect_height,
            0,
            palette_num,
        )
    };
}

#[unsafe(no_mangle)]
pub fn CopyWindowToVram8Bit(window_id: u8, mode: u8) {
    WINDOW_PTR.set(unsafe {
        // SAFETY: a global.
        crate::global::Link::new(window(window_id).as_ptr().cast())
    });
    let width = { tmpl_u8(window_id, TMPL_WIDTH) };
    let height = { tmpl_u8(window_id, TMPL_HEIGHT) };
    let size = (TILE_SIZE_8BPP as u32 * u32::from(width) * u32::from(height)) as u16;
    WINDOW_SIZE_8BIT.set(size);

    let bg = { tmpl_u8(window_id, TMPL_BG) };
    if mode == COPYWIN_GFX || mode == COPYWIN_FULL {
        // SAFETY: the window\'s own pixels, `size` bytes of them.
        LoadBgTiles(
            bg,
            tile_data(window_id).rom().cast(),
            size,
            base_block(window_id),
        );
    }
    if mode == COPYWIN_MAP || mode == COPYWIN_FULL {
        {
            CopyBgTilemapBufferToVram(bg)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_layout_matches_the_arm_structure() {
        assert_eq!(core::mem::size_of::<WindowTemplate>(), 8);
        assert_eq!(core::mem::offset_of!(Window, tileData), 8);
        assert_eq!(core::mem::size_of::<BitmapArm>(), 8);
    }

    #[test]
    fn attribute_ids_match_the_enumeration() {
        assert_eq!(
            [
                WINDOW_BG,
                WINDOW_TILEMAP_LEFT,
                WINDOW_TILEMAP_TOP,
                WINDOW_WIDTH,
                WINDOW_HEIGHT,
                WINDOW_PALETTE_NUM,
                WINDOW_BASE_BLOCK,
                WINDOW_TILE_DATA
            ],
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
    }

    #[test]
    fn a_bitmap_is_built_in_arm_layout() {
        let bitmap = BitmapArm::new(crate::global::Link::NULL, 0x1234, 0x5678);
        assert_eq!(&bitmap.0[4..6], &0x1234u16.to_le_bytes());
        assert_eq!(&bitmap.0[6..8], &0x5678u16.to_le_bytes());
    }

    #[test]
    fn scroll_source_offsets_cross_into_the_next_tile_every_eight_rows() {
        let width = 10u32;
        let offset = |d: u32| ((width * (d & !7)) | (d & 7)) * 4;
        // Within the first tile the step is one row of four bytes.
        assert_eq!(offset(0), 0);
        assert_eq!(offset(1), 4);
        assert_eq!(offset(7), 28);
        // Row eight is the first row of the tile one window-row down.
        assert_eq!(offset(8), width * 8 * 4);
        assert_eq!(offset(9), width * 8 * 4 + 4);
    }
}
