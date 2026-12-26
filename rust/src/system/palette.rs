//! Translated from `src/palette.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    dead_code,
    unused_assignments,
    unused_variables
)]

#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::task::gTasks;
use crate::task::{DestroyTask, GetWordTaskArg, SetWordTaskArg};
use crate::task::{task_func, task_get, task_set};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
// The C's names for task and sprite data slots.
const tCoeff: usize = 0;
const tCoeffTarget: usize = 1;
const tCoeffDelta: usize = 2;
const tDelay: usize = 3;
const tColor: usize = 7;
const tId: usize = 8;
// Data tables (translate with cdata.py): sDummyPaletteStructTemplate sRoundedDownGrayscaleMap

/// `struct PaletteStruct`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PaletteStruct {
    pub template: crate::global::Link<PaletteStructTemplate>,
    bits_4: u32,
    pub countdown1: u8,
    pub countdown2: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PaletteStruct {}

impl PaletteStruct {
    #[inline(always)]
    pub fn active(&self) -> u32 {
        self.bits_4 & 0x1
    }
    #[inline(always)]
    pub fn set_active(&mut self, v: u32) {
        self.bits_4 = (self.bits_4 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn flag(&self) -> u32 {
        (self.bits_4 >> 1) & 0x1
    }
    #[inline(always)]
    pub fn set_flag(&mut self, v: u32) {
        self.bits_4 = (self.bits_4 & !(0x1 << 1)) | ((v & 0x1) << 1);
    }
    #[inline(always)]
    pub fn baseDestOffset(&self) -> u32 {
        (self.bits_4 >> 2) & 0x1ff
    }
    #[inline(always)]
    pub fn set_baseDestOffset(&mut self, v: u32) {
        self.bits_4 = (self.bits_4 & !(0x1ff << 2)) | ((v & 0x1ff) << 2);
    }
    #[inline(always)]
    pub fn destOffset(&self) -> u32 {
        (self.bits_4 >> 11) & 0x3ff
    }
    #[inline(always)]
    pub fn set_destOffset(&mut self, v: u32) {
        self.bits_4 = (self.bits_4 & !(0x3ff << 11)) | ((v & 0x3ff) << 11);
    }
    #[inline(always)]
    pub fn srcIndex(&self) -> u32 {
        (self.bits_4 >> 21) & 0x7f
    }
    #[inline(always)]
    pub fn set_srcIndex(&mut self, v: u32) {
        self.bits_4 = (self.bits_4 & !(0x7f << 21)) | ((v & 0x7f) << 21);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for PaletteStruct {}

unsafe impl Sync for PaletteStruct {}

/// `struct PaletteStructTemplate`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PaletteStructTemplate {
    pub id: u16,
    pub src: crate::global::Link<u16>,
    bits_8: u16,
    pub time1: u8,
    bits_11: u8,
    pub time2: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PaletteStructTemplate {}

impl PaletteStructTemplate {
    #[inline(always)]
    pub fn pst_field_8_0(&self) -> u16 {
        ((self.bits_8 as u32) & 0x1) as u16
    }
    #[inline(always)]
    pub fn set_pst_field_8_0(&mut self, v: u16) {
        self.bits_8 = (self.bits_8 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn unused(&self) -> u16 {
        ((self.bits_8 as u32 >> 1) & 0x1ff) as u16
    }
    #[inline(always)]
    pub fn set_unused(&mut self, v: u16) {
        self.bits_8 = (self.bits_8 & !(0x1ff << 1)) | ((v & 0x1ff) << 1);
    }
    #[inline(always)]
    pub fn size(&self) -> u16 {
        ((self.bits_8 as u32 >> 10) & 0x1f) as u16
    }
    #[inline(always)]
    pub fn set_size(&mut self, v: u16) {
        self.bits_8 = (self.bits_8 & !(0x1f << 10)) | ((v & 0x1f) << 10);
    }
    #[inline(always)]
    pub fn srcCount(&self) -> u8 {
        ((self.bits_11 as u32) & 0x1f) as u8
    }
    #[inline(always)]
    pub fn set_srcCount(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !0x1f) | (v & 0x1f);
    }
    #[inline(always)]
    pub fn state(&self) -> u8 {
        ((self.bits_11 as u32 >> 5) & 0x7) as u8
    }
    #[inline(always)]
    pub fn set_state(&mut self, v: u8) {
        self.bits_11 = (self.bits_11 & !(0x7 << 5)) | ((v & 0x7) << 5);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for PaletteStructTemplate {}

unsafe impl Sync for PaletteStructTemplate {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PaletteStruct>() == 12);
    assert!(offset_of!(PaletteStruct, template) == 0);
    assert!(offset_of!(PaletteStruct, bits_4) == 4);
    assert!(offset_of!(PaletteStruct, countdown1) == 8);
    assert!(offset_of!(PaletteStruct, countdown2) == 9);
    assert!(size_of::<PaletteStructTemplate>() == 16);
    assert!(offset_of!(PaletteStructTemplate, id) == 0);
    assert!(offset_of!(PaletteStructTemplate, src) == 4);
    assert!(offset_of!(PaletteStructTemplate, bits_8) == 8);
    assert!(offset_of!(PaletteStructTemplate, time1) == 10);
    assert!(offset_of!(PaletteStructTemplate, bits_11) == 11);
    assert!(offset_of!(PaletteStructTemplate, time2) == 12);
};

const FAST_FADE: u16 = 1;
const HARDWARE_FADE: u16 = 2;
const NORMAL_FADE: u16 = 0;
const NUM_PALETTE_STRUCTS: u8 = 16;
const tPalettes: u8 = 5;

static sDummyPaletteStructTemplate: Table<PaletteStructTemplate> =
    Table::of(&crate::data::palette::sDummyPaletteStructTemplate);
static sRoundedDownGrayscaleMap: Table<CArray<u8, 32>> =
    Table::of(&crate::data::palette::sRoundedDownGrayscaleMap);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPlttBufferUnfaded: crate::global::Global<Aligned<CArray<u16, 512>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPlttBufferFaded: crate::global::Global<Aligned<CArray<u16, 512>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPaletteStructs: crate::global::Global<CArray<PaletteStruct, 16>> =
    crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPaletteFade: crate::global::Global<PaletteFadeControl> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFiller: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPlttBufferTransferPending: crate::global::Global<u32> =
    crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPaletteDecompressionBuffer: crate::global::Global<Aligned<CArray<u8, 1024>>> =
    crate::global::Global::new(Aligned(zeroed()));

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

#[unsafe(no_mangle)]
pub fn LoadCompressedPalette(src: crate::global::Loan<'_, u32>, offset: u16, size: u16) {
    LZDecompressWram(
        src,
        crate::global::Loan::to(crate::gl!(&gPaletteDecompressionBuffer[0])).cast(),
    );
    CpuSet(
        crate::global::Loan::to(crate::gl!(&gPaletteDecompressionBuffer[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[offset])).cast(),
        (size as i32 / 2) as u32 & 0x1FFFFF,
    );
    CpuSet(
        crate::global::Loan::to(crate::gl!(&gPaletteDecompressionBuffer[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[offset])).cast(),
        (size as i32 / 2) as u32 & 0x1FFFFF,
    );
}
#[unsafe(no_mangle)]
pub fn LoadPalette(src: crate::global::Loan<'_, u8>, offset: u16, size: u16) {
    CpuSet(
        src.cast(),
        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[offset])).cast(),
        (size as i32 / 2) as u32 & 0x1FFFFF,
    );
    CpuSet(
        src.cast(),
        crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[offset])).cast(),
        (size as i32 / 2) as u32 & 0x1FFFFF,
    );
}
#[unsafe(no_mangle)]
pub fn FillPalette(value: u16, offset: u16, size: u16) {
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, value);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[offset])).cast(),
                0x1000000 | (size as i32 / 2) as u32 & 0x1FFFFF,
            );
        }
    }
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, value);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[offset])).cast(),
                0x1000000 | (size as i32 / 2) as u32 & 0x1FFFFF,
            );
        }
    }
}
#[unsafe(no_mangle)]
pub fn TransferPlttBuffer() {
    if crate::gl!(gPaletteFade.bufferTransferDisabled()) == 0 {
        {
            let mut _src: crate::global::Loan<'_, u8> =
                crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast();
            let mut _dest: crate::global::Loan<'_, u8> =
                crate::global::Link::<u8>::video(PLTT as usize).cast();
            let mut _size: u32 = PLTT_SIZE;
            {
                {
                    {
                        let dmaRegs: crate::global::Loan<'_, u32> =
                            crate::global::Link::<u32>::io(67109076_);
                        dmaRegs.write_volatile(_src.addr() as u32);
                        (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                        (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                        let _ = (dmaRegs.at(2)).read_volatile();
                    }
                }
            }
        }
        sPlttBufferTransferPending.set(FALSE as u32);
        if crate::gl!(gPaletteFade.mode()) == HARDWARE_FADE
            && crate::gl!(gPaletteFade.active()) != 0
        {
            UpdateBlendRegisters();
        }
    }
}
#[unsafe(no_mangle)]
pub fn UpdatePaletteFade() -> u8 {
    let mut result: u8 = 0;
    let dummy: u8 = 0;
    if sPlttBufferTransferPending.get() != 0 {
        return PALETTE_FADE_STATUS_LOADING;
    }
    if crate::gl!(gPaletteFade.mode()) == NORMAL_FADE {
        result = UpdateNormalPaletteFade();
    } else if crate::gl!(gPaletteFade.mode()) == FAST_FADE {
        result = UpdateFastPaletteFade();
    } else {
        result = UpdateHardwarePaletteFade();
    }
    sPlttBufferTransferPending.set(crate::gl!(gPaletteFade.multipurpose1) | dummy as u32);
    result
}
#[unsafe(no_mangle)]
pub fn ResetPaletteFade() {
    for i in 0..NUM_PALETTE_STRUCTS {
        PaletteStruct_Reset(i);
    }
    ResetPaletteFadeControl();
}
fn ReadPlttIntoBuffers() {
    let pltt: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::video(PLTT as usize);
    for i in 0..512u16 {
        crate::gl!(gPlttBufferUnfaded[i] = *pltt.at(i));
        crate::gl!(gPlttBufferFaded[i] = *pltt.at(i));
    }
}
#[unsafe(no_mangle)]
pub fn BeginNormalPaletteFade(
    selectedPalettes: u32,
    mut delay: i8,
    startY: u8,
    targetY: u8,
    blendColor: u16,
) -> u8 {
    let mut temp: u8 = 0;
    let color: u16 = blendColor;
    if crate::gl!(gPaletteFade.active()) != 0 {
        return FALSE;
    } else {
        crate::gl!(gPaletteFade.set_deltaY(2));
        if delay < 0 {
            crate::gl!(
                gPaletteFade.set_deltaY(crate::gl!(gPaletteFade.deltaY()) + delay as u8 * 255)
            );
            delay = 0;
        }
        crate::gl!(gPaletteFade.multipurpose1 = selectedPalettes);
        crate::gl!(gPaletteFade.set_delayCounter(delay as u8));
        crate::gl!(gPaletteFade.set_multipurpose2(delay as u16));
        crate::gl!(gPaletteFade.set_y(startY as u16));
        crate::gl!(gPaletteFade.set_targetY(targetY as u16));
        crate::gl!(gPaletteFade.set_blendColor(color));
        crate::gl!(gPaletteFade.set_active(TRUE as u16));
        crate::gl!(gPaletteFade.set_mode(NORMAL_FADE));
        if startY < targetY {
            crate::gl!(gPaletteFade.set_yDec(0));
        } else {
            crate::gl!(gPaletteFade.set_yDec(1));
        }
        UpdatePaletteFade();
        temp = crate::gl!(gPaletteFade.bufferTransferDisabled()) as u8;
        crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
        CpuSet(
            crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
            crate::global::Link::<u8>::video(PLTT as usize).cast(),
            0x4000100,
        );
        sPlttBufferTransferPending.set(FALSE as u32);
        if crate::gl!(gPaletteFade.mode()) == HARDWARE_FADE
            && crate::gl!(gPaletteFade.active()) != 0
        {
            UpdateBlendRegisters();
        }
        crate::gl!(gPaletteFade.set_bufferTransferDisabled(temp as u16));
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn BeginPlttFade(selectedPalettes: u32, delay: u8, startY: u8, targetY: u8, blendColor: u16) -> u8 {
    ReadPlttIntoBuffers();
    BeginNormalPaletteFade(selectedPalettes, delay as i8, startY, targetY, blendColor)
}
fn PaletteStruct_Run(a1: u8, unkFlags: crate::global::Loan<'_, u32>) {
    for i in 0..NUM_PALETTE_STRUCTS {
        'l1: {
            let palstruct: &crate::global::Global<PaletteStruct> = crate::gl!(&sPaletteStructs[i]);
            if crate::gl!(palstruct.active()) != 0
                && (*crate::gl!(palstruct.template)).pst_field_8_0() == a1 as u16
            {
                if crate::gl!(palstruct.srcIndex())
                    == (*crate::gl!(palstruct.template)).srcCount() as u32
                {
                    PaletteStruct_TryEnd(palstruct);
                    if crate::gl!(palstruct.active()) == 0 {
                        break 'l1;
                    }
                }
                if crate::gl!(palstruct.countdown1) == 0 {
                    PaletteStruct_Copy(palstruct, unkFlags);
                } else {
                    crate::gl!(palstruct.countdown1 -= 1);
                }
                PaletteStruct_Blend(palstruct, unkFlags);
            }
        }
    }
}
fn PaletteStruct_Copy(
    palStruct: &crate::global::Global<PaletteStruct>,
    mut unkFlags: crate::global::Loan<'_, u32>,
) {
    let mut srcIndex: i32 = 0;
    let mut srcCount: i32 = 0;
    let mut i: u8 = 0;
    let mut srcOffset: u16 =
        crate::gl!(palStruct.srcIndex()) as u16 * (*crate::gl!(palStruct.template)).size();
    if (*crate::gl!(palStruct.template)).pst_field_8_0() == 0 {
        while (i as u16) < (*crate::gl!(palStruct.template)).size() {
            {
                let gl_v = *(*crate::gl!(palStruct.template)).src.at(srcOffset);
                let gl_i0 = crate::gl!(palStruct.destOffset());
                crate::gl!(gPlttBufferUnfaded[gl_i0] = gl_v)
            };
            {
                let gl_v = *(*crate::gl!(palStruct.template)).src.at(srcOffset);
                let gl_i1 = crate::gl!(palStruct.destOffset());
                crate::gl!(gPlttBufferFaded[gl_i1] = gl_v)
            };
            i += 1;
            crate::gl!(palStruct.set_destOffset(crate::gl!(palStruct.destOffset()) + 1));
            srcOffset += 1;
        }
    } else {
        while (i as u16) < (*crate::gl!(palStruct.template)).size() {
            {
                let gl_v = *(*crate::gl!(palStruct.template)).src.at(srcOffset);
                let gl_i2 = crate::gl!(palStruct.destOffset());
                crate::gl!(gPlttBufferFaded[gl_i2] = gl_v)
            };
            i += 1;
            crate::gl!(palStruct.set_destOffset(crate::gl!(palStruct.destOffset()) + 1));
            srcOffset += 1;
        }
    }
    crate::gl!(palStruct.set_destOffset(crate::gl!(palStruct.baseDestOffset())));
    crate::gl!(palStruct.countdown1 = (*crate::gl!(palStruct.template)).time1);
    crate::gl!(palStruct.set_srcIndex(crate::gl!(palStruct.srcIndex()) + 1));
    srcIndex = crate::gl!(palStruct.srcIndex()) as i32;
    srcCount = (*crate::gl!(palStruct.template)).srcCount() as i32;
    if srcIndex >= srcCount {
        if crate::gl!(palStruct.countdown2) != 0 {
            crate::gl!(palStruct.countdown2 -= 1);
        }
        crate::gl!(palStruct.set_srcIndex(0));
    }
    *unkFlags |= shl_i32(1, crate::gl!(palStruct.baseDestOffset()) >> 4) as u32;
}
fn PaletteStruct_Blend(
    palStruct: &crate::global::Global<PaletteStruct>,
    unkFlags: crate::global::Loan<'_, u32>,
) {
    if crate::gl!(gPaletteFade.active()) != 0
        && shl_i32(1, crate::gl!(palStruct.baseDestOffset()) >> 4) as u32
            & crate::gl!(gPaletteFade.multipurpose1)
            != 0
    {
        if (*crate::gl!(palStruct.template)).pst_field_8_0() == 0 {
            if crate::gl!(gPaletteFade.delayCounter()) as u16
                != crate::gl!(gPaletteFade.multipurpose2())
            {
                BlendPalette(
                    crate::gl!(palStruct.baseDestOffset()) as u16,
                    (*crate::gl!(palStruct.template)).size(),
                    crate::gl!(gPaletteFade.y()) as u8,
                    crate::gl!(gPaletteFade.blendColor()),
                );
            }
        } else {
            if crate::gl!(gPaletteFade.delayCounter()) == 0
                && crate::gl!(palStruct.countdown1) != (*crate::gl!(palStruct.template)).time1
            {
                let srcOffset: u32 = crate::gl!(palStruct.srcIndex())
                    * (*crate::gl!(palStruct.template)).size() as u32;
                let mut i: u8 = 0;
                while (i as u16) < (*crate::gl!(palStruct.template)).size() {
                    {
                        let gl_v = *(*crate::gl!(palStruct.template))
                            .src
                            .at(srcOffset + i as u32);
                        let gl_i3 = crate::gl!(palStruct.baseDestOffset()) + i as u32;
                        crate::gl!(gPlttBufferFaded[gl_i3] = gl_v)
                    };
                    i += 1;
                }
            }
        }
    }
}
fn PaletteStruct_TryEnd(pal: &crate::global::Global<PaletteStruct>) {
    if crate::gl!(pal.countdown2) == 0 {
        let state: i32 = (*crate::gl!(pal.template)).state() as i32;
        if state == 0 {
            crate::gl!(pal.set_srcIndex(0));
            crate::gl!(pal.countdown1 = (*crate::gl!(pal.template)).time1);
            crate::gl!(pal.countdown2 = (*crate::gl!(pal.template)).time2);
            crate::gl!(pal.set_destOffset(crate::gl!(pal.baseDestOffset())));
        } else {
            if state < 0 {
                return;
            }
            if state > 2 {
                return;
            }
            PaletteStruct_ResetById((*crate::gl!(pal.template)).id);
        }
    } else {
        crate::gl!(pal.countdown2 -= 1);
    }
}
pub fn PaletteStruct_ResetById(id: u16) {
    let paletteNum: u8 = PaletteStruct_GetPalNum(id);
    if paletteNum != NUM_PALETTE_STRUCTS {
        PaletteStruct_Reset(paletteNum);
    }
}
fn PaletteStruct_Reset(paletteNum: u8) {
    crate::gl!(
        sPaletteStructs[paletteNum].template = {
            // SAFETY: a table in ROM.
            crate::global::Rom::of(&*sDummyPaletteStructTemplate).link()
        }
    );
    crate::gl!(sPaletteStructs[paletteNum].set_active(FALSE as u32));
    crate::gl!(sPaletteStructs[paletteNum].set_baseDestOffset(0));
    crate::gl!(sPaletteStructs[paletteNum].set_destOffset(0));
    crate::gl!(sPaletteStructs[paletteNum].set_srcIndex(0));
    crate::gl!(sPaletteStructs[paletteNum].set_flag(0));
    crate::gl!(sPaletteStructs[paletteNum].countdown1 = 0);
    crate::gl!(sPaletteStructs[paletteNum].countdown2 = 0);
}
pub fn ResetPaletteFadeControl() {
    crate::gl!(gPaletteFade.multipurpose1 = 0);
    crate::gl!(gPaletteFade.set_multipurpose2(0));
    crate::gl!(gPaletteFade.set_delayCounter(0));
    crate::gl!(gPaletteFade.set_y(0));
    crate::gl!(gPaletteFade.set_targetY(0));
    crate::gl!(gPaletteFade.set_blendColor(0));
    crate::gl!(gPaletteFade.set_active(FALSE as u16));
    crate::gl!(gPaletteFade.set_multipurpose2(0));
    crate::gl!(gPaletteFade.set_yDec(0));
    crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
    crate::gl!(gPaletteFade.set_shouldResetBlendRegisters(FALSE as u16));
    crate::gl!(gPaletteFade.set_hardwareFadeFinishing(FALSE as u16));
    crate::gl!(gPaletteFade.set_softwareFadeFinishing(FALSE as u16));
    crate::gl!(gPaletteFade.set_softwareFadeFinishingCounter(0));
    crate::gl!(gPaletteFade.set_objPaletteToggle(0));
    crate::gl!(gPaletteFade.set_deltaY(2));
}
fn PaletteStruct_SetUnusedFlag(id: u16) {
    let paletteNum: u8 = PaletteStruct_GetPalNum(id);
    if paletteNum != NUM_PALETTE_STRUCTS {
        crate::gl!(sPaletteStructs[paletteNum].set_flag(TRUE as u32));
    }
}
fn PaletteStruct_ClearUnusedFlag(id: u16) {
    let paletteNum: u8 = PaletteStruct_GetPalNum(id);
    if paletteNum != NUM_PALETTE_STRUCTS {
        crate::gl!(sPaletteStructs[paletteNum].set_flag(FALSE as u32));
    }
}
fn PaletteStruct_GetPalNum(id: u16) -> u8 {
    for i in 0..NUM_PALETTE_STRUCTS {
        if (*crate::gl!(sPaletteStructs[i].template)).id == id {
            return i;
        }
    }
    NUM_PALETTE_STRUCTS
}
fn UpdateNormalPaletteFade() -> u8 {
    let mut paletteOffset: u16 = 0;
    let mut selectedPalettes: u16 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        return PALETTE_FADE_STATUS_DONE as u8;
    }
    if IsSoftwarePaletteFadeFinishing() != 0 {
        return (if crate::gl!(gPaletteFade.active()) != 0 {
            PALETTE_FADE_STATUS_ACTIVE
        } else {
            PALETTE_FADE_STATUS_DONE
        }) as u8;
    } else {
        if crate::gl!(gPaletteFade.objPaletteToggle()) == 0 {
            if (crate::gl!(gPaletteFade.delayCounter()) as u16)
                < crate::gl!(gPaletteFade.multipurpose2())
            {
                crate::gl!(
                    gPaletteFade.set_delayCounter(crate::gl!(gPaletteFade.delayCounter()) + 1)
                );
                return 2;
            }
            crate::gl!(gPaletteFade.set_delayCounter(0));
        }
        paletteOffset = 0;
        if crate::gl!(gPaletteFade.objPaletteToggle()) == 0 {
            selectedPalettes = crate::gl!(gPaletteFade.multipurpose1) as u16;
        } else {
            selectedPalettes = (crate::gl!(gPaletteFade.multipurpose1) >> 16) as u16;
            paletteOffset = OBJ_PLTT_OFFSET;
        }
        while selectedPalettes != 0 {
            if selectedPalettes as i32 & 1 != 0 {
                BlendPalette(
                    paletteOffset,
                    16,
                    crate::gl!(gPaletteFade.y()) as u8,
                    crate::gl!(gPaletteFade.blendColor()),
                );
            }
            selectedPalettes >>= 1;
            paletteOffset += 16;
        }
        crate::gl!(
            gPaletteFade.set_objPaletteToggle(crate::gl!(gPaletteFade.objPaletteToggle()) ^ 1)
        );
        if crate::gl!(gPaletteFade.objPaletteToggle()) == 0 {
            if crate::gl!(gPaletteFade.y()) == crate::gl!(gPaletteFade.targetY()) {
                crate::gl!(gPaletteFade.multipurpose1 = 0);
                crate::gl!(gPaletteFade.set_softwareFadeFinishing(TRUE as u16));
            } else {
                let mut val: i8 = 0;
                if crate::gl!(gPaletteFade.yDec()) == 0 {
                    val = crate::gl!(gPaletteFade.y()) as i8;
                    val += crate::gl!(gPaletteFade.deltaY()) as i8;
                    if val as i32 > crate::gl!(gPaletteFade.targetY()) as i32 {
                        val = crate::gl!(gPaletteFade.targetY()) as i8;
                    }
                    crate::gl!(gPaletteFade.set_y(val as u16));
                } else {
                    val = crate::gl!(gPaletteFade.y()) as i8;
                    val -= crate::gl!(gPaletteFade.deltaY()) as i8;
                    if (val as i32) < crate::gl!(gPaletteFade.targetY()) as i32 {
                        val = crate::gl!(gPaletteFade.targetY()) as i8;
                    }
                    crate::gl!(gPaletteFade.set_y(val as u16));
                }
            }
        }
        return (if crate::gl!(gPaletteFade.active()) != 0 {
            PALETTE_FADE_STATUS_ACTIVE
        } else {
            PALETTE_FADE_STATUS_DONE
        }) as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn InvertPlttBuffer(mut selectedPalettes: u32) {
    let mut paletteOffset: u16 = 0;
    while selectedPalettes != 0 {
        if selectedPalettes & 1 != 0 {
            for i in 0..16u8 {
                {
                    let gl_v = !{
                        let gl_i5 = paletteOffset as i32 + i as i32;
                        crate::gl!(gPlttBufferFaded[gl_i5])
                    };
                    let gl_i4 = paletteOffset as i32 + i as i32;
                    crate::gl!(gPlttBufferFaded[gl_i4] = gl_v)
                };
            }
        }
        selectedPalettes >>= 1;
        paletteOffset += 16;
    }
}
pub fn TintPlttBuffer(mut selectedPalettes: u32, r: i8, g: i8, b: i8) {
    let mut paletteOffset: u16 = 0;
    while selectedPalettes != 0 {
        if selectedPalettes & 1 != 0 {
            for i in 0..16u8 {
                let data: &crate::global::Global<PlttData> = {
                    let gl_i6 = paletteOffset as i32 + i as i32;
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[gl_i6]))
                        .cast::<PlttData>()
                        .r()
                };
                crate::gl!(data.set_r(crate::gl!(data.r()) + r as u16));
                crate::gl!(data.set_g(crate::gl!(data.g()) + g as u16));
                crate::gl!(data.set_b(crate::gl!(data.b()) + b as u16));
            }
        }
        selectedPalettes >>= 1;
        paletteOffset += 16;
    }
}
pub fn UnfadePlttBuffer(mut selectedPalettes: u32) {
    let mut paletteOffset: u16 = 0;
    while selectedPalettes != 0 {
        if selectedPalettes & 1 != 0 {
            for i in 0..16u8 {
                {
                    let gl_v = {
                        let gl_i8 = paletteOffset as i32 + i as i32;
                        crate::gl!(gPlttBufferUnfaded[gl_i8])
                    };
                    let gl_i7 = paletteOffset as i32 + i as i32;
                    crate::gl!(gPlttBufferFaded[gl_i7] = gl_v)
                };
            }
        }
        selectedPalettes >>= 1;
        paletteOffset += 16;
    }
}
pub fn BeginFastPaletteFade(submode: u8) {
    crate::gl!(gPaletteFade.set_deltaY(2));
    BeginFastPaletteFadeInternal(submode);
}
fn BeginFastPaletteFadeInternal(submode: u8) {
    crate::gl!(gPaletteFade.set_y(31));
    crate::gl!(gPaletteFade.set_multipurpose2(submode as u16 & 0x3F));
    crate::gl!(gPaletteFade.set_active(TRUE as u16));
    crate::gl!(gPaletteFade.set_mode(FAST_FADE));
    if submode == FAST_FADE_IN_FROM_BLACK as u8 {
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
                    0x1000200,
                );
            }
        }
    }
    if submode == FAST_FADE_IN_FROM_WHITE as u8 {
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 32767);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
                    0x1000200,
                );
            }
        }
    }
    UpdatePaletteFade();
}
fn UpdateFastPaletteFade() -> u8 {
    let mut paletteOffsetStart: u16 = 0;
    let mut paletteOffsetEnd: u16 = 0;
    let mut r0: i8 = 0;
    let mut g0: i8 = 0;
    let mut b0: i8 = 0;
    let mut r: i8 = 0;
    let mut g: i8 = 0;
    let mut b: i8 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        return PALETTE_FADE_STATUS_DONE as u8;
    }
    if IsSoftwarePaletteFadeFinishing() != 0 {
        return (if crate::gl!(gPaletteFade.active()) != 0 {
            PALETTE_FADE_STATUS_ACTIVE
        } else {
            PALETTE_FADE_STATUS_DONE
        }) as u8;
    }
    if crate::gl!(gPaletteFade.objPaletteToggle()) != 0 {
        paletteOffsetStart = OBJ_PLTT_OFFSET;
        paletteOffsetEnd = 512;
    } else {
        paletteOffsetStart = 0;
        paletteOffsetEnd = OBJ_PLTT_OFFSET;
    }
    match crate::gl!(gPaletteFade.multipurpose2()) {
        FAST_FADE_IN_FROM_WHITE => {
            for i in paletteOffsetStart..paletteOffsetEnd {
                let unfaded: &crate::global::Global<PlttData> =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[i])).seen();
                r0 = crate::gl!(unfaded.r()) as i8;
                g0 = crate::gl!(unfaded.g()) as i8;
                b0 = crate::gl!(unfaded.b()) as i8;
                let faded: &crate::global::Global<PlttData> =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[i])).seen();
                r = crate::gl!(faded.r()) as i8 - 2;
                g = crate::gl!(faded.g()) as i8 - 2;
                b = crate::gl!(faded.b()) as i8 - 2;
                if r < r0 {
                    r = r0;
                }
                if g < g0 {
                    g = g0;
                }
                if b < b0 {
                    b = b0;
                }
                crate::gl!(gPlttBufferFaded[i] = r as u16 | (g as u16) << 5 | (b as u16) << 10);
            }
        }
        FAST_FADE_OUT_TO_WHITE => {
            for i in paletteOffsetStart..paletteOffsetEnd {
                let data: &crate::global::Global<PlttData> =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[i])).seen();
                r = crate::gl!(data.r()) as i8 + 2;
                g = crate::gl!(data.g()) as i8 + 2;
                b = crate::gl!(data.b()) as i8 + 2;
                if r > 31 {
                    r = 31;
                }
                if g > 31 {
                    g = 31;
                }
                if b > 31 {
                    b = 31;
                }
                crate::gl!(gPlttBufferFaded[i] = r as u16 | (g as u16) << 5 | (b as u16) << 10);
            }
        }
        FAST_FADE_IN_FROM_BLACK => {
            for i in paletteOffsetStart..paletteOffsetEnd {
                let unfaded: &crate::global::Global<PlttData> =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[i])).seen();
                r0 = crate::gl!(unfaded.r()) as i8;
                g0 = crate::gl!(unfaded.g()) as i8;
                b0 = crate::gl!(unfaded.b()) as i8;
                let faded: &crate::global::Global<PlttData> =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[i])).seen();
                r = crate::gl!(faded.r()) as i8 + 2;
                g = crate::gl!(faded.g()) as i8 + 2;
                b = crate::gl!(faded.b()) as i8 + 2;
                if r > r0 {
                    r = r0;
                }
                if g > g0 {
                    g = g0;
                }
                if b > b0 {
                    b = b0;
                }
                crate::gl!(gPlttBufferFaded[i] = r as u16 | (g as u16) << 5 | (b as u16) << 10);
            }
        }
        FAST_FADE_OUT_TO_BLACK => {
            for i in paletteOffsetStart..paletteOffsetEnd {
                let data: &crate::global::Global<PlttData> =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[i])).seen();
                r = crate::gl!(data.r()) as i8 - 2;
                g = crate::gl!(data.g()) as i8 - 2;
                b = crate::gl!(data.b()) as i8 - 2;
                if r < 0 {
                    r = 0;
                }
                if g < 0 {
                    g = 0;
                }
                if b < 0 {
                    b = 0;
                }
                crate::gl!(gPlttBufferFaded[i] = r as u16 | (g as u16) << 5 | (b as u16) << 10);
            }
        }
        _ => {}
    }
    crate::gl!(gPaletteFade.set_objPaletteToggle(crate::gl!(gPaletteFade.objPaletteToggle()) ^ 1));
    if crate::gl!(gPaletteFade.objPaletteToggle()) != 0 {
        return (if crate::gl!(gPaletteFade.active()) != 0 {
            PALETTE_FADE_STATUS_ACTIVE
        } else {
            PALETTE_FADE_STATUS_DONE
        }) as u8;
    }
    if (crate::gl!(gPaletteFade.y()) as i32 - crate::gl!(gPaletteFade.deltaY()) as i32) < 0 {
        crate::gl!(gPaletteFade.set_y(0));
    } else {
        crate::gl!(
            gPaletteFade
                .set_y(crate::gl!(gPaletteFade.y()) - crate::gl!(gPaletteFade.deltaY()) as u16)
        );
    }
    if crate::gl!(gPaletteFade.y()) == 0 {
        match crate::gl!(gPaletteFade.multipurpose2()) {
            FAST_FADE_IN_FROM_WHITE | FAST_FADE_IN_FROM_BLACK => {
                CpuSet(
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast(),
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
                    0x4000100,
                );
            }
            FAST_FADE_OUT_TO_WHITE => {
                let mut tmp: u32 = 0;
                crate::store!(tmp, 0xffffffff);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
                    0x5000100,
                );
            }
            FAST_FADE_OUT_TO_BLACK => {
                let mut tmp: u32 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
                    0x5000100,
                );
            }
            _ => {}
        }
        crate::gl!(gPaletteFade.set_mode(NORMAL_FADE));
        crate::gl!(gPaletteFade.set_softwareFadeFinishing(TRUE as u16));
    }
    (if crate::gl!(gPaletteFade.active()) != 0 {
        PALETTE_FADE_STATUS_ACTIVE
    } else {
        PALETTE_FADE_STATUS_DONE
    }) as u8
}
#[unsafe(no_mangle)]
pub fn BeginHardwarePaletteFade(
    blendCnt: u8,
    delay: u8,
    y: u8,
    targetY: u8,
    shouldResetBlendRegisters: u8,
) {
    crate::gl!(gPaletteFade.multipurpose1 = blendCnt as u32);
    crate::gl!(gPaletteFade.set_delayCounter(delay));
    crate::gl!(gPaletteFade.set_multipurpose2(delay as u16));
    crate::gl!(gPaletteFade.set_y(y as u16));
    crate::gl!(gPaletteFade.set_targetY(targetY as u16));
    crate::gl!(gPaletteFade.set_active(TRUE as u16));
    crate::gl!(gPaletteFade.set_mode(HARDWARE_FADE));
    crate::gl!(gPaletteFade.set_shouldResetBlendRegisters(shouldResetBlendRegisters as u16 & 1));
    crate::gl!(gPaletteFade.set_hardwareFadeFinishing(FALSE as u16));
    if y < targetY {
        crate::gl!(gPaletteFade.set_yDec(0));
    } else {
        crate::gl!(gPaletteFade.set_yDec(1));
    }
}
fn UpdateHardwarePaletteFade() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        return PALETTE_FADE_STATUS_DONE as u8;
    }
    if (crate::gl!(gPaletteFade.delayCounter()) as u16) < crate::gl!(gPaletteFade.multipurpose2()) {
        crate::gl!(gPaletteFade.set_delayCounter(crate::gl!(gPaletteFade.delayCounter()) + 1));
        return PALETTE_FADE_STATUS_DELAY;
    }
    crate::gl!(gPaletteFade.set_delayCounter(0));
    if crate::gl!(gPaletteFade.yDec()) == 0 {
        crate::gl!(gPaletteFade.set_y(crate::gl!(gPaletteFade.y()) + 1));
        if crate::gl!(gPaletteFade.y()) > crate::gl!(gPaletteFade.targetY()) {
            crate::gl!(
                gPaletteFade.set_hardwareFadeFinishing(
                    crate::gl!(gPaletteFade.hardwareFadeFinishing()) + 1
                )
            );
            crate::gl!(gPaletteFade.set_y(crate::gl!(gPaletteFade.y()) - 1));
        }
    } else {
        let y: i32 = ({
            let t1 = crate::gl!(gPaletteFade.y());
            crate::gl!(gPaletteFade.set_y(crate::gl!(gPaletteFade.y()) - 1));
            t1
        }) as i32;
        if y - 1 < crate::gl!(gPaletteFade.targetY()) as i32 {
            crate::gl!(
                gPaletteFade.set_hardwareFadeFinishing(
                    crate::gl!(gPaletteFade.hardwareFadeFinishing()) + 1
                )
            );
            crate::gl!(gPaletteFade.set_y(crate::gl!(gPaletteFade.y()) + 1));
        }
    }
    if crate::gl!(gPaletteFade.hardwareFadeFinishing()) != 0 {
        if crate::gl!(gPaletteFade.shouldResetBlendRegisters()) != 0 {
            crate::gl!(gPaletteFade.multipurpose1 = 0);
            crate::gl!(gPaletteFade.set_y(0));
        }
        crate::gl!(gPaletteFade.set_shouldResetBlendRegisters(FALSE as u16));
    }
    (if crate::gl!(gPaletteFade.active()) != 0 {
        PALETTE_FADE_STATUS_ACTIVE
    } else {
        PALETTE_FADE_STATUS_DONE
    }) as u8
}
fn UpdateBlendRegisters() {
    SetGpuReg(
        REG_OFFSET_BLDCNT,
        crate::gl!(gPaletteFade.multipurpose1) as u16,
    );
    SetGpuReg(REG_OFFSET_BLDY, crate::gl!(gPaletteFade.y()));
    if crate::gl!(gPaletteFade.hardwareFadeFinishing()) != 0 {
        crate::gl!(gPaletteFade.set_hardwareFadeFinishing(FALSE as u16));
        crate::gl!(gPaletteFade.set_mode(0));
        crate::gl!(gPaletteFade.multipurpose1 = 0);
        crate::gl!(gPaletteFade.set_y(0));
        crate::gl!(gPaletteFade.set_active(FALSE as u16));
    }
}
fn IsSoftwarePaletteFadeFinishing() -> u8 {
    if crate::gl!(gPaletteFade.softwareFadeFinishing()) != 0 {
        if crate::gl!(gPaletteFade.softwareFadeFinishingCounter()) == 4 {
            crate::gl!(gPaletteFade.set_active(FALSE as u16));
            crate::gl!(gPaletteFade.set_softwareFadeFinishing(FALSE as u16));
            crate::gl!(gPaletteFade.set_softwareFadeFinishingCounter(0));
        } else {
            crate::gl!(gPaletteFade.set_softwareFadeFinishingCounter(
                crate::gl!(gPaletteFade.softwareFadeFinishingCounter()) + 1,
            ));
        }
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn BlendPalettes(mut selectedPalettes: u32, coeff: u8, color: u16) {
    let mut paletteOffset: u16 = 0;
    while selectedPalettes != 0 {
        if selectedPalettes & 1 != 0 {
            BlendPalette(paletteOffset, 16, coeff, color);
        }
        selectedPalettes >>= 1;
        paletteOffset += 16;
    }
}
pub fn BlendPalettesUnfaded(selectedPalettes: u32, coeff: u8, color: u16) {
    {
        let mut _src: crate::global::Loan<'_, u8> =
            crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast();
        let mut _dest: crate::global::Loan<'_, u8> =
            crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast();
        let mut _size: u32 = PLTT_SIZE;
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(_src.addr() as u32);
                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                    (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    BlendPalettes(selectedPalettes, coeff, color);
}
pub fn TintPalette_GrayScale(mut palette: crate::global::Loan<'_, u16>, count: u16) {
    let mut r: i32 = 0;
    let mut g: i32 = 0;
    let mut b: i32 = 0;
    let mut gray: u32 = 0;
    for i in 0..(count as i32) {
        r = *palette as i32 & 0x1F;
        g = (*palette >> 5) as i32 & 0x1F;
        b = (*palette >> 10) as i32 & 0x1F;
        gray = ((r * (0_f32 * 256_f32) as i16 as i32
            + g * (0_f32 * 256_f32) as i16 as i32
            + b * (0_f32 * 256_f32) as i16 as i32)
            >> 8) as u32;
        *({
            let t1 = palette;
            palette = palette.at(1);
            t1
        }) = (gray as u16) << 10 | (gray as u16) << 5 | gray as u16;
    }
}
pub fn TintPalette_GrayScale2(mut palette: crate::global::Loan<'_, u16>, count: u16) {
    let mut r: i32 = 0;
    let mut g: i32 = 0;
    let mut b: i32 = 0;
    let mut gray: u32 = 0;
    for i in 0..(count as i32) {
        r = *palette as i32 & 0x1F;
        g = (*palette >> 5) as i32 & 0x1F;
        b = (*palette >> 10) as i32 & 0x1F;
        gray = ((r * (0_f32 * 256_f32) as i16 as i32
            + g * (0_f32 * 256_f32) as i16 as i32
            + b * (0_f32 * 256_f32) as i16 as i32)
            >> 8) as u32;
        if gray > 31 {
            gray = 31;
        }
        gray = sRoundedDownGrayscaleMap[gray] as u32;
        *({
            let t1 = palette;
            palette = palette.at(1);
            t1
        }) = (gray as u16) << 10 | (gray as u16) << 5 | gray as u16;
    }
}
pub fn TintPalette_SepiaTone(mut palette: crate::global::Loan<'_, u16>, count: u16) {
    let mut r: i32 = 0;
    let mut g: i32 = 0;
    let mut b: i32 = 0;
    let mut gray: u32 = 0;
    for i in 0..(count as i32) {
        r = *palette as i32 & 0x1F;
        g = (*palette >> 5) as i32 & 0x1F;
        b = (*palette >> 10) as i32 & 0x1F;
        gray = ((r * (0_f32 * 256_f32) as i16 as i32
            + g * (0_f32 * 256_f32) as i16 as i32
            + b * (0_f32 * 256_f32) as i16 as i32)
            >> 8) as u32;
        r = ((1_f32 * 256_f32) as i16 as u16 as i32 * gray as u16 as i32) >> 8;
        g = ((1_f32 * 256_f32) as i16 as u16 as i32 * gray as u16 as i32) >> 8;
        b = ((0_f32 * 256_f32) as i16 as u16 as i32 * gray as u16 as i32) >> 8;
        if r > 31 {
            r = 31;
        }
        *({
            let t1 = palette;
            palette = palette.at(1);
            t1
        }) = (b as u16) << 10 | (g as u16) << 5 | r as u16;
    }
}
pub fn TintPalette_CustomTone(
    mut palette: crate::global::Loan<'_, u16>,
    count: u16,
    rTone: u16,
    gTone: u16,
    bTone: u16,
) {
    let mut r: i32 = 0;
    let mut g: i32 = 0;
    let mut b: i32 = 0;
    let mut gray: u32 = 0;
    for i in 0..(count as i32) {
        r = *palette as i32 & 0x1F;
        g = (*palette >> 5) as i32 & 0x1F;
        b = (*palette >> 10) as i32 & 0x1F;
        gray = ((r * (0_f32 * 256_f32) as i16 as i32
            + g * (0_f32 * 256_f32) as i16 as i32
            + b * (0_f32 * 256_f32) as i16 as i32)
            >> 8) as u32;
        r = (rTone as i32 * gray as u16 as i32) >> 8;
        g = (gTone as i32 * gray as u16 as i32) >> 8;
        b = (bTone as i32 * gray as u16 as i32) >> 8;
        if r > 31 {
            r = 31;
        }
        if g > 31 {
            g = 31;
        }
        if b > 31 {
            b = 31;
        }
        *({
            let t1 = palette;
            palette = palette.at(1);
            t1
        }) = (b as u16) << 10 | (g as u16) << 5 | r as u16;
    }
}
pub fn BlendPalettesGradually(
    selectedPalettes: u32,
    delay: i8,
    coeff: u8,
    coeffTarget: u8,
    color: u16,
    priority: u8,
    id: u8,
) {
    let taskId: u8 = CreateTask(Some(Task_BlendPalettesGradually), priority);
    task_set(taskId, tCoeff, coeff as i16);
    task_set(taskId, tCoeffTarget, coeffTarget as i16);
    if delay >= 0 {
        task_set(taskId, tDelay, delay as i16);
        task_set(taskId, tCoeffDelta, 1);
    } else {
        task_set(taskId, tDelay, 0);
        task_set(taskId, tCoeffDelta, -(delay as i16) + 1);
    }
    if coeffTarget < coeff {
        task_set(taskId, tCoeffDelta, -task_get(taskId, tCoeffDelta));
    }
    SetWordTaskArg(taskId, tPalettes, selectedPalettes);
    task_set(taskId, tColor, color as i16);
    task_set(taskId, tId, id as i16);
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
fn IsBlendPalettesGraduallyTaskActive(id: u8) -> u32 {
    for i in 0..NUM_TASKS {
        if crate::gl!(gTasks[i].isActive) == TRUE
            && task_func(i) == Some(Task_BlendPalettesGradually as fn(u8))
            && task_get(i, tId) == id as i16
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn DestroyBlendPalettesGraduallyTask() {
    let mut taskId: u8 = 0;
    loop {
        taskId = FindTaskIdByFunc(Some(Task_BlendPalettesGradually));
        if taskId == TASK_NONE {
            break;
        }
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_BlendPalettesGradually(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    let mut target: i16 = 0;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let palettes: u32 = GetWordTaskArg(taskId, tPalettes);
    if ({
        *data.at(4) += 1;
        *data.at(4)
    }) > *data.at(3)
    {
        *data.at(4) = 0;
        BlendPalettes(palettes, *data as u8, *data.at(7) as u16);
        target = *data.at(1);
        if *data == target {
            DestroyTask(taskId);
        } else {
            *data += *data.at(2);
            if *data.at(2) >= 0 {
                if *data < target {
                    return;
                }
            } else if *data > target {
                return;
            }
            *data = target;
        }
    }
}
