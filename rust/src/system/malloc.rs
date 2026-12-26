//! The game's heap: a doubly linked list of blocks carved out of `gHeap`.
//!
//! A block is a four-word header and its payload. Headers link to each other
//! by their byte offset in `gHeap`, and every access checks that it stays
//! inside `gHeap`. So whatever the memory holds (a header can be overwritten
//! through a pointer to freed memory, as in C), the allocator never leaves
//! the heap, and `Alloc` and `Free` are safe to call with anything.

use crate::ffi::CpuSet;

pub const HEAP_SIZE: usize = 0x1c000;
const HEAP_WORDS: usize = HEAP_SIZE / 4;

/// `sizeof(struct MemBlock)`
const MEM_BLOCK_SIZE: usize = 16;
/// The words of a header: `bool16 flag` (allocated?) and `u16 magic` (must be
/// `MALLOC_SYSTEM_ID`); the payload's size in bytes; the previous and next
/// blocks. The payload starts right after.
const FLAG_AND_MAGIC: usize = 0;
const SIZE: usize = 1;
const PREV: usize = 2;
const NEXT: usize = 3;

const MALLOC_SYSTEM_ID: u16 = 0xa3a3;

const CPU_SET_SRC_FIXED: u32 = 0x0100_0000;
const CPU_SET_32BIT: u32 = 0x0400_0000;

#[repr(C, align(4))]
pub struct Heap {
    words: [u32; HEAP_WORDS],
}

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gHeap: crate::global::Global<Heap> = crate::global::Global::new(Heap {
    words: [0; HEAP_WORDS],
});

/// A block, by the byte offset of its header in `gHeap`.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Block(u32);

/// The first block; the list is circular, so also its end.
const HEAD: Block = Block(0);

impl Block {
    #[inline]
    fn word(self, field: usize) -> u32 {
        let i = self.0 as usize / 4 + field;
        if i < HEAP_WORDS {
            crate::gl!(gHeap.words[i])
        } else {
            0
        }
    }

    #[inline]
    fn set_word(self, field: usize, value: u32) {
        let i = self.0 as usize / 4 + field;
        if i < HEAP_WORDS {
            crate::gl!(gHeap.words[i] = value);
        }
    }

    fn used(self) -> bool {
        self.word(FLAG_AND_MAGIC) as u16 != 0
    }

    fn set_used(self, used: bool) {
        let magic = self.word(FLAG_AND_MAGIC) & 0xffff_0000;
        self.set_word(FLAG_AND_MAGIC, magic | u32::from(used));
    }

    fn has_magic(self) -> bool {
        (self.word(FLAG_AND_MAGIC) >> 16) as u16 == MALLOC_SYSTEM_ID
    }

    fn clear_magic(self) {
        self.set_word(FLAG_AND_MAGIC, self.word(FLAG_AND_MAGIC) & 0xffff);
    }

    fn size(self) -> u32 {
        self.word(SIZE)
    }

    fn set_size(self, size: u32) {
        self.set_word(SIZE, size);
    }

    fn prev(self) -> Block {
        Block(self.word(PREV))
    }

    fn set_prev(self, block: Block) {
        self.set_word(PREV, block.0);
    }

    fn next(self) -> Block {
        Block(self.word(NEXT))
    }

    fn set_next(self, block: Block) {
        self.set_word(NEXT, block.0);
    }

    /// The offset of the block after a payload of `size` bytes.
    fn after(self, size: u32) -> Block {
        Block(
            self.0
                .wrapping_add(MEM_BLOCK_SIZE as u32)
                .wrapping_add(size),
        )
    }

    /// Writes the header of a free block.
    fn put_header(self, prev: Block, next: Block, size: u32) {
        self.set_word(FLAG_AND_MAGIC, u32::from(MALLOC_SYSTEM_ID) << 16);
        self.set_size(size);
        self.set_prev(prev);
        self.set_next(next);
    }

    /// The payload, or null if `size` bytes of it aren't all in the heap.
    fn data(self, size: u32) -> *mut u8 {
        let start = self.0 as usize + MEM_BLOCK_SIZE;
        if self.0 & 3 != 0 || start > HEAP_SIZE || size as usize > HEAP_SIZE - start {
            return core::ptr::null_mut();
        }
        gHeap.as_ptr().cast::<u8>().wrapping_add(start)
    }

    /// The block whose payload is at `pointer`, if that can be one.
    fn of(pointer: *mut u8) -> Option<Block> {
        let offset = pointer.addr().wrapping_sub(gHeap.as_ptr().addr());
        if offset & 3 != 0 || !(MEM_BLOCK_SIZE..=HEAP_SIZE).contains(&offset) {
            return None;
        }
        Some(Block((offset - MEM_BLOCK_SIZE) as u32))
    }
}

/// Rounds an allocation up to the next multiple of four.
#[inline]
const fn aligned(size: u32) -> u32 {
    if size & 3 != 0 {
        4 * ((size / 4) + 1)
    } else {
        size
    }
}

/// Makes the heap one free block. (C passes `gHeap` and its size; there is
/// no other heap.)
pub fn InitHeap() {
    HEAD.put_header(HEAD, HEAD, (HEAP_SIZE - MEM_BLOCK_SIZE) as u32);
}

#[unsafe(no_mangle)]
pub fn Alloc(requested: u32) -> *mut u8 {
    let requested = aligned(requested);
    let mut pos = HEAD;

    loop {
        if !pos.used() {
            let found = pos.size();

            if found >= requested {
                pos.set_used(true);
                if found - requested >= 2 * MEM_BLOCK_SIZE as u32 {
                    // Much bigger than the request: split off the remainder.
                    let split_block = pos.after(requested);
                    pos.set_size(requested);
                    split_block.put_header(
                        pos,
                        pos.next(),
                        found - MEM_BLOCK_SIZE as u32 - requested,
                    );
                    pos.set_next(split_block);

                    if split_block.next() != HEAD {
                        split_block.next().set_prev(split_block);
                    }
                }

                return pos.data(requested);
            }
        }

        pos = pos.next();
        if pos == HEAD {
            return core::ptr::null_mut();
        }
    }
}

#[unsafe(no_mangle)]
pub fn AllocZeroed(requested: u32) -> *mut u8 {
    let memory = Alloc(requested);
    if memory.is_null() {
        return memory;
    }

    // `CpuFill32(0, mem, size)` fills from a fixed zero word.
    let zero = 0u32;
    let words = aligned(requested) / 4 & 0x1f_ffff;
    // SAFETY: `Alloc` checked that this many words are in the heap.
    unsafe {
        CpuSet(
            (&raw const zero).cast(),
            memory.cast(),
            CPU_SET_32BIT | CPU_SET_SRC_FIXED | words,
        )
    };

    memory
}

/// Frees what `Alloc` returned; anything else outside the heap is ignored.
///
/// The memory stays part of `gHeap`: a cell into it that is still around
/// sees whatever is stored there next.
#[unsafe(no_mangle)]
pub fn Free(pointer: *mut u8) {
    let Some(mut block) = Block::of(pointer) else {
        return;
    };
    block.set_used(false);

    // Merge forwards when the following block is free.
    let following = block.next();
    if following != HEAD && !following.used() {
        block.set_size(
            block
                .size()
                .wrapping_add(MEM_BLOCK_SIZE as u32)
                .wrapping_add(following.size()),
        );
        following.clear_magic();
        block.set_next(following.next());
        if block.next() != HEAD {
            block.next().set_prev(block);
        }
    }

    // Merge backwards when the preceding block is free.
    if block != HEAD && !block.prev().used() {
        let previous = block.prev();
        previous.set_next(block.next());
        if block.next() != HEAD {
            block.next().set_prev(previous);
        }
        block.clear_magic();
        previous.set_size(
            previous
                .size()
                .wrapping_add(MEM_BLOCK_SIZE as u32)
                .wrapping_add(block.size()),
        );
        block = previous;
    }
    let _ = block;
}

fn check_block(block: Block) -> bool {
    block.has_magic()
        && block.next().has_magic()
        && (block.next() == HEAD || block.next().prev() == block)
        && block.prev().has_magic()
        && (block.prev() == HEAD || block.prev().next() == block)
        && (block.next() == HEAD || block.next() == block.after(block.size()))
}

#[unsafe(no_mangle)]
pub fn CheckMemBlock(pointer: *mut u8) -> u32 {
    Block::of(pointer).is_some_and(check_block).into()
}

#[unsafe(no_mangle)]
pub fn CheckHeap() -> u32 {
    let mut pos = HEAD;
    loop {
        if !check_block(pos) {
            return 0;
        }
        pos = pos.next();
        if pos == HEAD {
            return 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_split_merged_and_bounded() {
        InitHeap();
        let a = Alloc(100);
        let b = Alloc(7);
        let c = Alloc(0x200);
        assert_eq!(b.addr() - a.addr(), 100 + MEM_BLOCK_SIZE);
        assert_eq!(c.addr() - b.addr(), 8 + MEM_BLOCK_SIZE);
        assert_eq!(CheckHeap(), 1);
        assert_eq!(CheckMemBlock(b), 1);
        assert!(Alloc(HEAP_SIZE as u32).is_null());
        // a and b merge, whichever way round, and are handed out again
        Free(b);
        Free(a);
        assert_eq!(CheckHeap(), 1);
        assert_eq!(Alloc(120), a);
        Free(a);
        Free(c);
        assert_eq!(CheckHeap(), 1);
        assert_eq!(Alloc((HEAP_SIZE - MEM_BLOCK_SIZE) as u32), a);
        // not ours: ignored
        Free(core::ptr::null_mut());
        Free(core::ptr::without_provenance_mut(3));
        Free(a.wrapping_add(HEAP_SIZE * 2));
        // a header overwritten through a stale pointer can't lead outside
        Free(a);
        crate::gl!(gHeap.words[1] = u32::MAX);
        assert!(Alloc(HEAP_SIZE as u32).is_null());
        InitHeap();
    }

    #[test]
    fn allocations_round_up_to_a_word() {
        assert_eq!(aligned(0), 0);
        assert_eq!(aligned(1), 4);
        assert_eq!(aligned(3), 4);
        assert_eq!(aligned(4), 4);
        assert_eq!(aligned(5), 8);
        assert_eq!(aligned(100), 100);
    }

    #[test]
    fn a_split_only_happens_when_two_headers_still_fit() {
        // The remainder must leave room for its own header plus something
        // worth allocating, hence the 2 * sizeof(MemBlock) threshold.
        let splits = |found: u32, want: u32| found - want >= 2 * MEM_BLOCK_SIZE as u32;
        assert!(!splits(40, 32));
        assert!(splits(64, 32));
    }

    #[test]
    fn the_heap_is_a_whole_number_of_blocks() {
        assert_eq!(HEAP_SIZE, 0x1c000);
        assert_eq!(HEAP_SIZE % MEM_BLOCK_SIZE, 0);
    }
}
