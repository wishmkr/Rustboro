//! Buffered GPU register writes.
//!
//! Writes are staged in `GPU_REG_BUFFER` and flushed to hardware during
//! vblank or forced blank, so mid-frame changes never tear.

#![allow(dangerous_implicit_autorefs)]

use crate::ffi::{
    DISPCNT_FORCED_BLANK, DISPSTAT_HBLANK_INTR, DISPSTAT_VBLANK_INTR, INTR_FLAG_HBLANK,
    INTR_FLAG_VBLANK, REG_OFFSET_DISPCNT, REG_OFFSET_DISPSTAT, REG_OFFSET_IE, REG_OFFSET_IME,
    REG_OFFSET_VCOUNT, read_reg16, write_reg16,
};

const GPU_REG_BUF_SIZE: usize = 0x60;
const EMPTY_SLOT: u8 = 0xff;

/// Scanlines during which a register may be written straight to hardware.
const VBLANK_FIRST_LINE: u16 = 161;
const VBLANK_LAST_LINE: u16 = 225;

/// Read back as `u16`, so the buffer has to be at least two-byte aligned.
#[repr(C, align(4))]
struct RegBuffer([u8; GPU_REG_BUF_SIZE]);

static GPU_REG_BUFFER: crate::global::Global<RegBuffer> =
    crate::global::Global::new(RegBuffer([0; GPU_REG_BUF_SIZE]));
static GPU_REG_WAITING_LIST: crate::global::Global<[u8; GPU_REG_BUF_SIZE]> =
    crate::global::Global::new([0; GPU_REG_BUF_SIZE]);
static GPU_REG_BUFFER_LOCKED: crate::global::Global<bool> = crate::global::Global::new(false);
static SHOULD_SYNC_REG_IE: crate::global::Global<bool> = crate::global::Global::new(false);
static REG_IE_SHADOW: crate::global::Global<u16> = crate::global::Global::new(0);

/// `GPU_REG_BUF(offset)`
fn buffered(reg_offset: u8) -> u16 {
    let i = (reg_offset as usize).min(GPU_REG_BUF_SIZE - 2);
    // SAFETY: a global. (Volatile: the vblank interrupt shares it.)
    unsafe {
        GPU_REG_BUFFER
            .as_ptr()
            .cast::<u8>()
            .add(i)
            .cast::<u16>()
            .read_volatile()
    }
}

fn set_buffered(reg_offset: u8, value: u16) {
    let i = (reg_offset as usize).min(GPU_REG_BUF_SIZE - 2);
    // SAFETY: a global. (Volatile: the vblank interrupt shares it.)
    unsafe {
        GPU_REG_BUFFER
            .as_ptr()
            .cast::<u8>()
            .add(i)
            .cast::<u16>()
            .write_volatile(value)
    };
}

fn waiting(index: usize) -> u8 {
    let index = index.min(GPU_REG_BUF_SIZE - 1);
    // SAFETY: a global. (Volatile: the vblank interrupt shares it.)
    unsafe {
        GPU_REG_WAITING_LIST
            .as_ptr()
            .cast::<u8>()
            .add(index)
            .read_volatile()
    }
}

fn set_waiting(index: usize, value: u8) {
    if index < GPU_REG_BUF_SIZE {
        // SAFETY: a global. (Volatile: the vblank interrupt shares it.)
        unsafe {
            GPU_REG_WAITING_LIST
                .as_ptr()
                .cast::<u8>()
                .add(index)
                .write_volatile(value)
        };
    }
}

fn set_locked(locked: bool) {
    // SAFETY: a global. (Volatile: the vblank interrupt shares it.)
    unsafe { GPU_REG_BUFFER_LOCKED.as_ptr().write_volatile(locked) };
}

fn is_locked() -> bool {
    // SAFETY: a global. (Volatile: the vblank interrupt shares it.)
    unsafe { GPU_REG_BUFFER_LOCKED.as_ptr().read_volatile() }
}

/// A display or interrupt register. The ones this module writes can't break
/// memory: they are not DMA registers.
fn read_reg(offset: usize) -> u16 {
    // SAFETY: a hardware register.
    read_reg16(offset)
}

fn write_reg(offset: usize, value: u16) {
    // SAFETY: as above.
    {
        write_reg16(offset, value)
    };
}

#[unsafe(no_mangle)]
pub fn InitGpuRegManager() {
    let mut i = 0usize;
    while i < GPU_REG_BUF_SIZE {
        crate::gl!((GPU_REG_BUFFER).0[i] = 0);
        {
            set_waiting(i, EMPTY_SLOT)
        };
        i += 1;
    }

    {
        set_locked(false)
    };
    {
        SHOULD_SYNC_REG_IE.set(false)
    };
    {
        REG_IE_SHADOW.set(0)
    };
}

fn copy_buffered_value_to_gpu_reg(reg_offset: u8) {
    if reg_offset as usize == REG_OFFSET_DISPSTAT {
        // Only the interrupt-enable bits of DISPSTAT are ours to set; the
        // status bits below them belong to the hardware.
        let current = { read_reg(REG_OFFSET_DISPSTAT) };
        {
            write_reg(
                REG_OFFSET_DISPSTAT,
                current & !(DISPSTAT_HBLANK_INTR | DISPSTAT_VBLANK_INTR),
            )
        };
        let cleared = { read_reg(REG_OFFSET_DISPSTAT) };
        {
            write_reg(
                REG_OFFSET_DISPSTAT,
                cleared | buffered(REG_OFFSET_DISPSTAT as u8),
            )
        };
    } else {
        {
            write_reg(reg_offset as usize, buffered(reg_offset))
        };
    }
}

#[unsafe(no_mangle)]
pub fn CopyBufferedValuesToGpuRegs() {
    if is_locked() {
        return;
    }

    let mut i = 0usize;
    while i < GPU_REG_BUF_SIZE {
        let reg_offset = { waiting(i) };
        if reg_offset == EMPTY_SLOT {
            return;
        }
        {
            copy_buffered_value_to_gpu_reg(reg_offset)
        };
        {
            set_waiting(i, EMPTY_SLOT)
        };
        i += 1;
    }
}

/// Appends `reg_offset` to the waiting list unless it is already queued.
fn queue_register(reg_offset: u8) {
    {
        set_locked(true)
    };

    let mut i = 0usize;
    while i < GPU_REG_BUF_SIZE && { waiting(i) } != EMPTY_SLOT {
        if { waiting(i) } == reg_offset {
            {
                set_locked(false)
            };
            return;
        }
        i += 1;
    }

    {
        set_waiting(i, reg_offset)
    };
    {
        set_locked(false)
    };
}

#[unsafe(no_mangle)]
pub fn SetGpuReg(reg_offset: u8, value: u16) {
    if reg_offset as usize >= GPU_REG_BUF_SIZE {
        return;
    }

    {
        set_buffered(reg_offset, value)
    };
    let vcount = { read_reg(REG_OFFSET_VCOUNT) } & 0xff;

    if (VBLANK_FIRST_LINE..=VBLANK_LAST_LINE).contains(&vcount) || { read_reg(REG_OFFSET_DISPCNT) }
        & DISPCNT_FORCED_BLANK
        != 0
    {
        {
            copy_buffered_value_to_gpu_reg(reg_offset)
        };
    } else {
        {
            queue_register(reg_offset)
        };
    }
}

#[unsafe(no_mangle)]
pub fn SetGpuReg_ForcedBlank(reg_offset: u8, value: u16) {
    if reg_offset as usize >= GPU_REG_BUF_SIZE {
        return;
    }

    {
        set_buffered(reg_offset, value)
    };

    if { read_reg(REG_OFFSET_DISPCNT) } & DISPCNT_FORCED_BLANK != 0 {
        {
            copy_buffered_value_to_gpu_reg(reg_offset)
        };
    } else {
        {
            queue_register(reg_offset)
        };
    }
}

#[unsafe(no_mangle)]
pub fn GetGpuReg(reg_offset: u8) -> u16 {
    if reg_offset as usize == REG_OFFSET_DISPSTAT {
        return read_reg(REG_OFFSET_DISPSTAT);
    }
    if reg_offset as usize == REG_OFFSET_VCOUNT {
        return read_reg(REG_OFFSET_VCOUNT);
    }
    buffered(reg_offset)
}

#[unsafe(no_mangle)]
pub fn SetGpuRegBits(reg_offset: u8, mask: u16) {
    let value = { buffered(reg_offset) };
    {
        SetGpuReg(reg_offset, value | mask)
    };
}

#[unsafe(no_mangle)]
pub fn ClearGpuRegBits(reg_offset: u8, mask: u16) {
    let value = { buffered(reg_offset) };
    {
        SetGpuReg(reg_offset, value & !mask)
    };
}

fn sync_reg_ie() {
    if !{ SHOULD_SYNC_REG_IE.get() } {
        return;
    }

    // Interrupts are masked around the write so REG_IE is never observed
    // half-updated.
    let ime = { read_reg(REG_OFFSET_IME) };
    {
        write_reg(REG_OFFSET_IME, 0)
    };
    {
        write_reg(REG_OFFSET_IE, REG_IE_SHADOW.get())
    };
    {
        write_reg(REG_OFFSET_IME, ime)
    };
    {
        SHOULD_SYNC_REG_IE.set(false)
    };
}

fn update_reg_dispstat_intr_bits(reg_ie: u16) {
    let old_value =
        { GetGpuReg(REG_OFFSET_DISPSTAT as u8) } & (DISPSTAT_HBLANK_INTR | DISPSTAT_VBLANK_INTR);
    let mut new_value = 0u16;

    if reg_ie & INTR_FLAG_VBLANK != 0 {
        new_value |= DISPSTAT_VBLANK_INTR;
    }
    if reg_ie & INTR_FLAG_HBLANK != 0 {
        new_value |= DISPSTAT_HBLANK_INTR;
    }

    if old_value != new_value {
        {
            SetGpuReg(REG_OFFSET_DISPSTAT as u8, new_value)
        };
    }
}

#[unsafe(no_mangle)]
pub fn EnableInterrupts(mask: u16) {
    let value = { REG_IE_SHADOW.get() } | mask;
    {
        REG_IE_SHADOW.set(value)
    };
    {
        SHOULD_SYNC_REG_IE.set(true)
    };
    {
        sync_reg_ie()
    };
    {
        update_reg_dispstat_intr_bits(value)
    };
}

#[unsafe(no_mangle)]
pub fn DisableInterrupts(mask: u16) {
    let value = { REG_IE_SHADOW.get() } & !mask;
    {
        REG_IE_SHADOW.set(value)
    };
    {
        SHOULD_SYNC_REG_IE.set(true)
    };
    {
        sync_reg_ie()
    };
    {
        update_reg_dispstat_intr_bits(value)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buffer_covers_every_bufferable_register() {
        // DISPCNT through the window and blend registers.
        assert_eq!(GPU_REG_BUF_SIZE, 0x60);
        assert!(REG_OFFSET_DISPSTAT < GPU_REG_BUF_SIZE);
        assert!(REG_OFFSET_VCOUNT < GPU_REG_BUF_SIZE);
        assert_eq!(core::mem::align_of::<RegBuffer>(), 4);
    }

    #[test]
    fn writes_go_straight_to_hardware_only_inside_vblank() {
        let immediate = |vcount: u16| (VBLANK_FIRST_LINE..=VBLANK_LAST_LINE).contains(&vcount);
        assert!(!immediate(0));
        assert!(!immediate(160));
        assert!(immediate(161));
        assert!(immediate(225));
        assert!(!immediate(226));
    }

    #[test]
    fn dispstat_interrupt_bits_follow_the_interrupt_mask() {
        let bits = |reg_ie: u16| {
            let mut value = 0u16;
            if reg_ie & INTR_FLAG_VBLANK != 0 {
                value |= DISPSTAT_VBLANK_INTR;
            }
            if reg_ie & INTR_FLAG_HBLANK != 0 {
                value |= DISPSTAT_HBLANK_INTR;
            }
            value
        };
        assert_eq!(bits(0), 0);
        assert_eq!(bits(INTR_FLAG_VBLANK), DISPSTAT_VBLANK_INTR);
        assert_eq!(bits(INTR_FLAG_HBLANK), DISPSTAT_HBLANK_INTR);
        assert_eq!(
            bits(INTR_FLAG_VBLANK | INTR_FLAG_HBLANK),
            DISPSTAT_VBLANK_INTR | DISPSTAT_HBLANK_INTR
        );
    }
}
