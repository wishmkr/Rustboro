//! Translated from `src/digit_obj_util.c` by tools/rustport/c2rs.py.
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
use crate::decompress::GetDecompressedDataSize;
use crate::sprite::{
    FreeSpritePaletteByTag, FreeSpriteTilesByTag, GetSpriteTileStartByTag, IndexOfSpritePaletteTag,
};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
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
// Data tables (translate with cdata.py): sTilesPerImage

/// `struct DigitPrinterAlloc`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DigitPrinterAlloc {
    pub count: u32,
    pub array: crate::global::Link<DigitPrinter>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DigitPrinterAlloc {}

unsafe impl Sync for DigitPrinterAlloc {}

/// `struct DigitPrinter`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DigitPrinter {
    pub isActive: u8,
    pub firstOamId: u8,
    pub strConvMode: u8,
    pub oamCount: u8,
    pub palTagIndex: u8,
    pub size: u8,
    pub shape: u8,
    pub priority: u8,
    pub xDelta: u8,
    pub tilesPerImage: u8,
    pub tileStart: u16,
    pub x: i16,
    pub y: i16,
    pub tileTag: u16,
    pub palTag: u16,
    pub pow10: u32,
    pub lastPrinted: i32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DigitPrinter {}

unsafe impl Sync for DigitPrinter {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<DigitPrinterAlloc>() == 8);
    assert!(offset_of!(DigitPrinterAlloc, count) == 0);
    assert!(offset_of!(DigitPrinterAlloc, array) == 4);
    assert!(size_of::<DigitPrinter>() == 28);
    assert!(offset_of!(DigitPrinter, isActive) == 0);
    assert!(offset_of!(DigitPrinter, firstOamId) == 1);
    assert!(offset_of!(DigitPrinter, strConvMode) == 2);
    assert!(offset_of!(DigitPrinter, oamCount) == 3);
    assert!(offset_of!(DigitPrinter, palTagIndex) == 4);
    assert!(offset_of!(DigitPrinter, size) == 5);
    assert!(offset_of!(DigitPrinter, shape) == 6);
    assert!(offset_of!(DigitPrinter, priority) == 7);
    assert!(offset_of!(DigitPrinter, xDelta) == 8);
    assert!(offset_of!(DigitPrinter, tilesPerImage) == 9);
    assert!(offset_of!(DigitPrinter, tileStart) == 10);
    assert!(offset_of!(DigitPrinter, x) == 12);
    assert!(offset_of!(DigitPrinter, y) == 14);
    assert!(offset_of!(DigitPrinter, tileTag) == 16);
    assert!(offset_of!(DigitPrinter, palTag) == 18);
    assert!(offset_of!(DigitPrinter, pow10) == 20);
    assert!(offset_of!(DigitPrinter, lastPrinted) == 24);
};

static sTilesPerImage: Table<CArray<CArray<u8, 4>, 4>> =
    Table((&raw const crate::data::digit_obj_util::sTilesPerImage).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sOamWork: crate::global::Slot<DigitPrinterAlloc> = crate::global::Slot::new();
static DrawNumObjsMinusInFront_oamId: crate::global::Global<i32> = crate::global::Global::new(0);
static DrawNumObjsMinusInFront_curDigit: crate::global::Global<i32> = crate::global::Global::new(0);
static DrawNumObjsMinusInFront_firstDigit: crate::global::Global<i32> =
    crate::global::Global::new(0);

/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn DigitObjUtil_Init(count: u32) -> u32 {
    if !sOamWork.link().is_null() {
        DigitObjUtil_Free();
    }
    sOamWork.alloc(8);
    if sOamWork.link().is_null() {
        return FALSE as u32;
    }
    crate::gl!((sOamWork.r()).array = Alloc(28 * count).cast());
    if crate::gl!((sOamWork.r()).array).is_null() {
        Free(sOamWork.link().cast());
        return FALSE as u32;
    }
    crate::gl!((sOamWork.r()).count = count);
    for i in 0..count {
        (*crate::gl!((sOamWork.r()).array).at(i)).isActive = FALSE;
        (*crate::gl!((sOamWork.r()).array).at(i)).firstOamId = 0xFF;
    }
    TRUE as u32
}
pub fn DigitObjUtil_Free() {
    if !sOamWork.link().is_null() {
        if !crate::gl!((sOamWork.r()).array).is_null() {
            let mut i: u32 = 0;
            while i < crate::gl!((sOamWork.r()).count) {
                DigitObjUtil_DeletePrinter(i);
                i += 1;
            }
            Free(crate::gl!((sOamWork.r()).array).cast());
        }
        Free(sOamWork.link().cast());
        sOamWork.clear();
    }
}
pub fn DigitObjUtil_CreatePrinter(
    id: u32,
    num: i32,
    template: &crate::global::Global<DigitObjUtilTemplate>,
) -> u32 {
    if sOamWork.link().is_null() {
        return FALSE as u32;
    }
    if (*crate::gl!((sOamWork.r()).array).at(id)).isActive != 0 {
        return FALSE as u32;
    }
    (*crate::gl!((sOamWork.r()).array).at(id)).firstOamId =
        GetFirstOamId(crate::gl!(template.oamCount));
    if (*crate::gl!((sOamWork.r()).array).at(id)).firstOamId == 0xFF {
        return FALSE as u32;
    }
    (*crate::gl!((sOamWork.r()).array).at(id)).tileStart =
        GetSpriteTileStartByTag(crate::gl!((crate::gl!(template.spriteSheet).r()).tag));
    if (*crate::gl!((sOamWork.r()).array).at(id)).tileStart == 0xFFFF {
        if crate::gl!((crate::gl!(template.spriteSheet).r()).size) != 0 {
            (*crate::gl!((sOamWork.r()).array).at(id)).tileStart =
                LoadSpriteSheet(crate::gl!(template.spriteSheet));
        } else {
            let mut compSpriteSheet: CompressedSpriteSheet =
                *(crate::gl!(template.spriteSheet)).cast::<CompressedSpriteSheet>();
            compSpriteSheet.size = GetDecompressedDataSize(
                crate::gl!((crate::gl!(template.spriteSheet).r()).data)
                    .rom()
                    .cast(),
            ) as u16;
            (*crate::gl!((sOamWork.r()).array).at(id)).tileStart =
                LoadCompressedSpriteSheet(crate::global::lend(&mut compSpriteSheet));
        }
        if (*crate::gl!((sOamWork.r()).array).at(id)).tileStart == 0xFFFF {
            return FALSE as u32;
        }
    }
    (*crate::gl!((sOamWork.r()).array).at(id)).palTagIndex =
        IndexOfSpritePaletteTag(crate::gl!((crate::gl!(template.spritePal).r()).tag));
    if (*crate::gl!((sOamWork.r()).array).at(id)).palTagIndex == 0xFF {
        (*crate::gl!((sOamWork.r()).array).at(id)).palTagIndex =
            LoadSpritePalette(crate::gl!(template.spritePal));
    }
    (*crate::gl!((sOamWork.r()).array).at(id)).strConvMode = crate::gl!(template.strConvMode());
    (*crate::gl!((sOamWork.r()).array).at(id)).oamCount = crate::gl!(template.oamCount);
    (*crate::gl!((sOamWork.r()).array).at(id)).x = crate::gl!(template.x);
    (*crate::gl!((sOamWork.r()).array).at(id)).y = crate::gl!(template.y);
    (*crate::gl!((sOamWork.r()).array).at(id)).shape = crate::gl!(template.shape());
    (*crate::gl!((sOamWork.r()).array).at(id)).size = crate::gl!(template.size());
    (*crate::gl!((sOamWork.r()).array).at(id)).priority = crate::gl!(template.priority());
    (*crate::gl!((sOamWork.r()).array).at(id)).xDelta = crate::gl!(template.xDelta);
    (*crate::gl!((sOamWork.r()).array).at(id)).tilesPerImage = GetTilesPerImage(
        crate::gl!(template.shape()) as u32,
        crate::gl!(template.size()) as u32,
    );
    (*crate::gl!((sOamWork.r()).array).at(id)).tileTag =
        crate::gl!((crate::gl!(template.spriteSheet).r()).tag);
    (*crate::gl!((sOamWork.r()).array).at(id)).palTag =
        crate::gl!((crate::gl!(template.spritePal).r()).tag);
    (*crate::gl!((sOamWork.r()).array).at(id)).isActive = TRUE;
    (*crate::gl!((sOamWork.r()).array).at(id)).pow10 = 1;
    for i in 1..(crate::gl!(template.oamCount) as u32) {
        (*crate::gl!((sOamWork.r()).array).at(id)).pow10 *= 10;
    }
    CopyWorkToOam(crate::gl!((sOamWork.r()).array).at(id).r());
    DigitObjUtil_PrintNumOn(id, num);
    TRUE as u32
}
fn CopyWorkToOam(objWork: &crate::global::Global<DigitPrinter>) {
    let mut oamId: u32 = crate::gl!(objWork.firstOamId) as u32;
    let mut x: u32 = crate::gl!(objWork.x) as u32;
    let oamCount: u32 = crate::gl!(objWork.oamCount) as u32 + 1;
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&gMain.oamBuffer[oamId])).cast(),
                0x1000000 | (8 * oamCount / 2) & 0x1FFFFF,
            );
        }
    }
    let mut i: u32 = 0;
    oamId = crate::gl!(objWork.firstOamId) as u32;
    while i < oamCount {
        crate::gl!(gMain.oamBuffer[oamId].set_y(crate::gl!(objWork.y) as u32));
        crate::gl!(gMain.oamBuffer[oamId].set_x(x));
        crate::gl!(gMain.oamBuffer[oamId].set_shape(crate::gl!(objWork.shape) as u32));
        crate::gl!(gMain.oamBuffer[oamId].set_size(crate::gl!(objWork.size) as u32));
        crate::gl!(gMain.oamBuffer[oamId].set_tileNum(crate::gl!(objWork.tileStart)));
        crate::gl!(gMain.oamBuffer[oamId].set_priority(crate::gl!(objWork.priority) as u16));
        crate::gl!(gMain.oamBuffer[oamId].set_paletteNum(crate::gl!(objWork.palTagIndex) as u16));
        x += crate::gl!(objWork.xDelta) as u32;
        i += 1;
        oamId += 1;
    }
    oamId -= 1;
    crate::gl!(
        gMain.oamBuffer[oamId]
            .set_x(crate::gl!(objWork.x) as u32 - crate::gl!(objWork.xDelta) as u32)
    );
    crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_ERASE as u32));
    crate::gl!(gMain.oamBuffer[oamId].set_tileNum(
        crate::gl!(objWork.tileStart) + crate::gl!(objWork.tilesPerImage) as u16 * 10
    ));
}
pub fn DigitObjUtil_PrintNumOn(id: u32, mut num: i32) {
    let mut sign: u32 = 0;
    if sOamWork.link().is_null() {
        return;
    }
    if (*crate::gl!((sOamWork.r()).array).at(id)).isActive == 0 {
        return;
    }
    (*crate::gl!((sOamWork.r()).array).at(id)).lastPrinted = num;
    if num < 0 {
        sign = TRUE as u32;
        num *= -1;
    } else {
        sign = FALSE as u32;
    }
    match (*crate::gl!((sOamWork.r()).array).at(id)).strConvMode {
        1 => {
            DrawNumObjsMinusInFront(crate::gl!((sOamWork.r()).array).at(id).r(), num, sign);
        }
        2 => {
            DrawNumObjsMinusInBack(crate::gl!((sOamWork.r()).array).at(id).r(), num, sign);
        }
        _ => {
            DrawNumObjsLeadingZeros(crate::gl!((sOamWork.r()).array).at(id).r(), num, sign);
        }
    }
}
fn DrawNumObjsLeadingZeros(objWork: &crate::global::Global<DigitPrinter>, mut num: i32, sign: u32) {
    let mut pow10: u32 = crate::gl!(objWork.pow10);
    let mut oamId: u32 = crate::gl!(objWork.firstOamId) as u32;
    while pow10 != 0 {
        let digit: u32 = div_u32(num as u32, pow10);
        num -= digit as i32 * pow10 as i32;
        pow10 /= 10;
        crate::gl!(gMain.oamBuffer[oamId].set_tileNum(
            digit as u16 * crate::gl!(objWork.tilesPerImage) as u16 + crate::gl!(objWork.tileStart)
        ));
        oamId += 1;
    }
    if sign != 0 {
        crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_OFF));
    } else {
        crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_ERASE as u32));
    }
}
fn DrawNumObjsMinusInFront(objWork: &crate::global::Global<DigitPrinter>, mut num: i32, sign: u32) {
    let mut pow10: u32 = crate::gl!(objWork.pow10);
    DrawNumObjsMinusInFront_oamId.set(crate::gl!(objWork.firstOamId) as i32);
    DrawNumObjsMinusInFront_curDigit.set(0);
    DrawNumObjsMinusInFront_firstDigit.set(-1);
    while pow10 != 0 {
        let digit: u32 = div_u32(num as u32, pow10);
        num -= digit as i32 * pow10 as i32;
        pow10 /= 10;
        if digit != 0 || DrawNumObjsMinusInFront_firstDigit.get() != -1 || pow10 == 0 {
            crate::gl!(
                gMain.oamBuffer[DrawNumObjsMinusInFront_oamId.get()].set_tileNum(
                    digit as u16 * crate::gl!(objWork.tilesPerImage) as u16
                        + crate::gl!(objWork.tileStart)
                )
            );
            crate::gl!(
                gMain.oamBuffer[DrawNumObjsMinusInFront_oamId.get()]
                    .set_affineMode(ST_OAM_AFFINE_OFF)
            );
            if DrawNumObjsMinusInFront_firstDigit.get() == -1 {
                DrawNumObjsMinusInFront_firstDigit.set(DrawNumObjsMinusInFront_curDigit.get());
            }
        } else {
            crate::gl!(
                gMain.oamBuffer[DrawNumObjsMinusInFront_oamId.get()]
                    .set_affineMode(ST_OAM_AFFINE_ERASE as u32)
            );
        }
        DrawNumObjsMinusInFront_oamId.set(DrawNumObjsMinusInFront_oamId.get() + 1);
        DrawNumObjsMinusInFront_curDigit.set(DrawNumObjsMinusInFront_curDigit.get() + 1);
    }
    if sign != 0 {
        crate::gl!(
            gMain.oamBuffer[DrawNumObjsMinusInFront_oamId.get()].set_affineMode(ST_OAM_AFFINE_OFF)
        );
        crate::gl!(gMain.oamBuffer[DrawNumObjsMinusInFront_oamId.get()].set_x(
            crate::gl!(objWork.x) as u32
                + (DrawNumObjsMinusInFront_firstDigit.get() as u32 - 1)
                    * crate::gl!(objWork.xDelta) as u32,
        ));
    } else {
        crate::gl!(
            gMain.oamBuffer[DrawNumObjsMinusInFront_oamId.get()]
                .set_affineMode(ST_OAM_AFFINE_ERASE as u32)
        );
    }
}
fn DrawNumObjsMinusInBack(objWork: &crate::global::Global<DigitPrinter>, mut num: i32, sign: u32) {
    let mut pow10: u32 = crate::gl!(objWork.pow10);
    let mut oamId: u32 = crate::gl!(objWork.firstOamId) as u32;
    let mut printingDigits: u32 = FALSE as u32;
    let mut nsprites: i32 = 0;
    while pow10 != 0 {
        let digit: u32 = div_u32(num as u32, pow10);
        num -= digit as i32 * pow10 as i32;
        pow10 /= 10;
        if digit != 0 || printingDigits != 0 || pow10 == 0 {
            printingDigits = TRUE as u32;
            crate::gl!(gMain.oamBuffer[oamId].set_tileNum(
                digit as u16 * crate::gl!(objWork.tilesPerImage) as u16
                    + crate::gl!(objWork.tileStart)
            ));
            crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_OFF));
            oamId += 1;
            nsprites += 1;
        }
    }
    while nsprites < crate::gl!(objWork.oamCount) as i32 {
        crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_ERASE as u32));
        oamId += 1;
        nsprites += 1;
    }
    if sign != 0 {
        crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_OFF));
    } else {
        crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_ERASE as u32));
    }
}
pub fn DigitObjUtil_DeletePrinter(id: u32) {
    let mut oamCount: i32 = 0;
    if sOamWork.link().is_null() {
        return;
    }
    if (*crate::gl!((sOamWork.r()).array).at(id)).isActive == 0 {
        return;
    }
    oamCount = (*crate::gl!((sOamWork.r()).array).at(id)).oamCount as i32 + 1;
    let mut oamId: i32 = (*crate::gl!((sOamWork.r()).array).at(id)).firstOamId as i32;
    let mut i: i32 = 0;
    while i < oamCount {
        crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_ERASE as u32));
        i += 1;
        oamId += 1;
    }
    if SharesTileWithAnyActive(id) == 0 {
        FreeSpriteTilesByTag((*crate::gl!((sOamWork.r()).array).at(id)).tileTag);
    }
    if SharesPalWithAnyActive(id) == 0 {
        FreeSpritePaletteByTag((*crate::gl!((sOamWork.r()).array).at(id)).palTag);
    }
    (*crate::gl!((sOamWork.r()).array).at(id)).isActive = FALSE;
}
pub fn DigitObjUtil_HideOrShow(id: u32, hide: u32) {
    let mut oamCount: i32 = 0;
    let mut i: i32 = 0;
    if sOamWork.link().is_null() {
        return;
    }
    if (*crate::gl!((sOamWork.r()).array).at(id)).isActive == 0 {
        return;
    }
    oamCount = (*crate::gl!((sOamWork.r()).array).at(id)).oamCount as i32 + 1;
    let mut oamId: i32 = (*crate::gl!((sOamWork.r()).array).at(id)).firstOamId as i32;
    if hide != 0 {
        i = 0;
        while i < oamCount {
            crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_ERASE as u32));
            i += 1;
            oamId += 1;
        }
    } else {
        i = 0;
        while i < oamCount {
            crate::gl!(gMain.oamBuffer[oamId].set_affineMode(ST_OAM_AFFINE_OFF));
            i += 1;
            oamId += 1;
        }
        DigitObjUtil_PrintNumOn(id, (*crate::gl!((sOamWork.r()).array).at(id)).lastPrinted);
    }
}
fn GetFirstOamId(oamCount: u8) -> u8 {
    let mut firstOamId: u16 = 64;
    for i in 0..crate::gl!((sOamWork.r()).count) {
        if (*crate::gl!((sOamWork.r()).array).at(i)).isActive == 0 {
            if (*crate::gl!((sOamWork.r()).array).at(i)).firstOamId != 0xFF
                && (*crate::gl!((sOamWork.r()).array).at(i)).oamCount <= oamCount
            {
                return (*crate::gl!((sOamWork.r()).array).at(i)).firstOamId;
            }
        } else {
            firstOamId += 1 + (*crate::gl!((sOamWork.r()).array).at(i)).oamCount as u16;
        }
    }
    if firstOamId as i32 + oamCount as i32 + 1 > 128 {
        return 0xFF;
    } else {
        return firstOamId as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SharesTileWithAnyActive(id: u32) -> u32 {
    for i in 0..crate::gl!((sOamWork.r()).count) {
        if (*crate::gl!((sOamWork.r()).array).at(i)).isActive != 0
            && i != id
            && (*crate::gl!((sOamWork.r()).array).at(i)).tileTag
                == (*crate::gl!((sOamWork.r()).array).at(id)).tileTag
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn SharesPalWithAnyActive(id: u32) -> u32 {
    for i in 0..crate::gl!((sOamWork.r()).count) {
        if (*crate::gl!((sOamWork.r()).array).at(i)).isActive != 0
            && i != id
            && (*crate::gl!((sOamWork.r()).array).at(i)).palTag
                == (*crate::gl!((sOamWork.r()).array).at(id)).palTag
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
#[unsafe(no_mangle)]
pub fn GetTilesPerImage(shape: u32, size: u32) -> u8 {
    sTilesPerImage[shape][size]
}
