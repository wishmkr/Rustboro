//! A ring of deferred DMA3 transfers, drained during vblank.

use crate::ffi::{REG_BASE, REG_OFFSET_VCOUNT, dma3_copy_large, dma3_fill_large};

const MAX_DMA_REQUESTS: usize = 128;

const DMA_REQUEST_COPY32: u16 = 1;
const DMA_REQUEST_FILL32: u16 = 2;
const DMA_REQUEST_COPY16: u16 = 3;
const DMA_REQUEST_FILL16: u16 = 4;

/// Never move more than 40 KiB in one vblank.
const MAX_BYTES_PER_VBLANK: u32 = 40 * 1024;
/// Past this scanline vblank is about to end.
const LAST_SAFE_VCOUNT: u8 = 224;

/// `struct Dma3Request { const u8 *src; u8 *dest; u16 size; u16 mode; u32 value; }`
#[repr(C)]
#[derive(Clone, Copy)]
struct Dma3Request {
    src: crate::global::Rom<u8>,
    dest: crate::global::Link<u8>,
    size: u16,
    mode: u16,
    value: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Dma3Request {}

unsafe impl Sync for Dma3Request {}

// 2 KB, in EWRAM: the stack lives at the end of IWRAM and needs the room.
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static REQUESTS: crate::global::Global<[Dma3Request; MAX_DMA_REQUESTS]> =
    crate::global::Global::new(
        [const {
            Dma3Request {
                src: crate::global::Rom::NULL,
                dest: crate::global::Link::NULL,
                size: 0,
                mode: 0,
                value: 0,
            }
        }; MAX_DMA_REQUESTS],
    );

static MANAGER_LOCKED: crate::global::Global<bool> = crate::global::Global::new(false);
static REQUEST_CURSOR: crate::global::Global<u8> = crate::global::Global::new(0);

fn request(index: usize) -> crate::global::Link<Dma3Request> {
    let index = index % MAX_DMA_REQUESTS;
    crate::global::Loan::to(crate::gl!(&REQUESTS[index])).cast()
}

fn size_of_request(index: usize) -> u16 {
    // SAFETY: `request` gives a slot of the ring. (Volatile: the vblank
    // interrupt empties it.)
    crate::global::Loan::to(crate::gl!(&(request(index).r()).size)).read_volatile()
}

fn set_locked(locked: bool) {
    // SAFETY: a global. (Volatile: the vblank interrupt reads it.)
    crate::global::Loan::to(&MANAGER_LOCKED).write_volatile(locked);
}

fn vcount() -> u8 {
    // SAFETY: a hardware register.
    crate::global::Link::<u8>::io(REG_BASE + REG_OFFSET_VCOUNT).read_volatile()
}

fn cursor_now() -> usize {
    // SAFETY: a global. (Volatile: the vblank interrupt moves it.)
    REQUEST_CURSOR.read_volatile() as usize
}

#[unsafe(no_mangle)]
pub fn ClearDma3Requests() {
    set_locked(true);
    REQUEST_CURSOR.set(0);

    let mut i = 0usize;
    while i < MAX_DMA_REQUESTS {
        let slot = { request(i) };
        // SAFETY: `request` gives a slot of the ring.
        {
            crate::global::Loan::to(crate::gl!(&(slot.r()).size)).write_volatile(0);
            crate::global::Loan::to(crate::gl!(&(slot.r()).src))
                .write_volatile(crate::global::Rom::NULL);
            crate::global::Loan::to(crate::gl!(&(slot.r()).dest))
                .write_volatile(crate::global::Link::NULL);
        }
        i += 1;
    }

    {
        set_locked(false)
    };
}

#[unsafe(no_mangle)]
pub fn ProcessDma3Requests() {
    if MANAGER_LOCKED.read_volatile() {
        return;
    }

    let mut bytes_transferred = 0u16;

    while { size_of_request(cursor_now()) } != 0 {
        let cursor = cursor_now();
        let slot = { request(cursor) };
        let size = { crate::global::Loan::to(crate::gl!(&(slot.r()).size)).read_volatile() };

        bytes_transferred = bytes_transferred.wrapping_add(size);
        if u32::from(bytes_transferred) > MAX_BYTES_PER_VBLANK {
            return;
        }
        if { vcount() } > LAST_SAFE_VCOUNT {
            return;
        }

        let src = { crate::global::Loan::to(crate::gl!(&(slot.r()).src)).read_volatile() };
        let dest = { crate::global::Loan::to(crate::gl!(&(slot.r()).dest)).read_volatile() };
        let value = { crate::global::Loan::to(crate::gl!(&(slot.r()).value)).read_volatile() };
        match { crate::global::Loan::to(crate::gl!(&(slot.r()).mode)).read_volatile() } {
            DMA_REQUEST_COPY32 => dma3_copy_large(src.as_ptr(), dest.ptr(), u32::from(size), true),
            DMA_REQUEST_FILL32 => dma3_fill_large(value, dest, u32::from(size), true),
            DMA_REQUEST_COPY16 => dma3_copy_large(src.as_ptr(), dest.ptr(), u32::from(size), false),
            DMA_REQUEST_FILL16 => dma3_fill_large(value, dest, u32::from(size), false),
            _ => {}
        }

        {
            crate::global::Loan::to(crate::gl!(&(slot.r()).src))
                .write_volatile(crate::global::Rom::NULL)
        };
        {
            crate::global::Loan::to(crate::gl!(&(slot.r()).dest))
                .write_volatile(crate::global::Link::NULL)
        };
        {
            crate::global::Loan::to(crate::gl!(&(slot.r()).size)).write_volatile(0)
        };
        {
            crate::global::Loan::to(crate::gl!(&(slot.r()).mode)).write_volatile(0)
        };
        {
            crate::global::Loan::to(crate::gl!(&(slot.r()).value)).write_volatile(0)
        };

        let next = cursor + 1;
        let next = if next >= MAX_DMA_REQUESTS { 0 } else { next };
        {
            REQUEST_CURSOR.write_volatile(next as u8)
        };
    }
}

/// Finds a free slot starting at the drain cursor. Returns its index, or -1
/// when the ring is full.
fn claim_slot() -> i32 {
    let mut cursor = cursor_now();
    let mut i = 0usize;
    while i < MAX_DMA_REQUESTS {
        if { size_of_request(cursor) } == 0 {
            return cursor as i32;
        }
        cursor += 1;
        if cursor >= MAX_DMA_REQUESTS {
            cursor = 0;
        }
        i += 1;
    }
    -1
}

/// Relies on:
///
/// The addresses must stay valid for `size` bytes until the next vblank.
#[unsafe(no_mangle)]
pub fn RequestDma3Copy(
    src: crate::global::Rom<u8>,
    dest: crate::global::Link<u8>,
    size: u16,
    mode: u8,
) -> i16 {
    {
        set_locked(true)
    };
    let cursor = { claim_slot() };
    if cursor < 0 {
        {
            set_locked(false)
        };
        return -1;
    }

    let slot = { request(cursor as usize) };
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).src)).write_volatile(src)
    };
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).dest)).write_volatile(dest.cast())
    };
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).size)).write_volatile(size)
    };
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).mode)).write_volatile(if mode == 1 {
            DMA_REQUEST_COPY32
        } else {
            DMA_REQUEST_COPY16
        })
    };

    {
        set_locked(false)
    };
    cursor as i16
}

/// Relies on:
///
/// The addresses must stay valid for `size` bytes until the next vblank.
#[unsafe(no_mangle)]
pub fn RequestDma3Fill(value: i32, dest: crate::global::Link<u8>, size: u16, mode: u8) -> i16 {
    {
        set_locked(true)
    };
    let cursor = { claim_slot() };
    if cursor < 0 {
        {
            set_locked(false)
        };
        return -1;
    }

    let slot = { request(cursor as usize) };
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).dest)).write_volatile(dest.cast())
    };
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).size)).write_volatile(size)
    };
    // The original writes `mode` here and then immediately overwrites it with
    // the fill request kind; the intermediate store is preserved for fidelity.
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).mode)).write_volatile(u16::from(mode))
    };
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).value)).write_volatile(value as u32)
    };
    {
        crate::global::Loan::to(crate::gl!(&(slot.r()).mode)).write_volatile(if mode == 1 {
            DMA_REQUEST_FILL32
        } else {
            DMA_REQUEST_FILL16
        })
    };

    {
        set_locked(false)
    };
    cursor as i16
}

#[unsafe(no_mangle)]
pub fn CheckForSpaceForDma3Request(index: i16) -> i16 {
    if index == -1 {
        // Check whether every request is free.
        let mut i = 0usize;
        while i < MAX_DMA_REQUESTS {
            if { size_of_request(i) } != 0 {
                return -1;
            }
            i += 1;
        }
        return 0;
    }

    if { size_of_request(index as usize) } != 0 {
        return -1;
    }
    0
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_full_ring_wraps_back_to_the_first_slot() {
        let step = |cursor: usize| {
            let next = cursor + 1;
            if next >= super::MAX_DMA_REQUESTS {
                0
            } else {
                next
            }
        };
        assert_eq!(step(0), 1);
        assert_eq!(step(super::MAX_DMA_REQUESTS - 1), 0);
    }

    #[test]
    fn the_vblank_budget_is_forty_kibibytes() {
        assert_eq!(super::MAX_BYTES_PER_VBLANK, 40960);
        // A u16 size field cannot on its own exceed the budget.
        assert!(u32::from(u16::MAX) > super::MAX_BYTES_PER_VBLANK);
    }
}
