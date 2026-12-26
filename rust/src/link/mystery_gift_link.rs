//! Block-transfer protocol for the Mystery Gift client and server: a small
//! header (identifier, CRC, size), then the payload in 252-byte blocks, then a
//! CRC check.

use crate::link::GetBlockReceivedStatus;
use crate::link::IsLinkTaskFinished;
use crate::link::ResetBlockReceivedFlag;
use crate::link_rfu_2::LinkRfu_FatalError;
use crate::util::CalcCRC16WithTable;

const MG_LINK_BUFFER_SIZE: u32 = 0x400;
/// Payload bytes per link block.
const BLOCK_PAYLOAD: u32 = 252;
/// `sizeof(gBlockRecvBuffer[0])`
const BLOCK_BUFFER_SIZE: usize = 0x100;

/// `struct MysteryGiftLink`, 40 bytes.
const L_STATE: usize = 0x00;
const L_SEND_PLAYER_ID: usize = 0x04;
const L_RECV_PLAYER_ID: usize = 0x05;
const L_RECV_IDENT: usize = 0x06;
const L_RECV_COUNTER: usize = 0x08;
const L_RECV_CRC: usize = 0x0a;
const L_RECV_SIZE: usize = 0x0c;
const L_SEND_IDENT: usize = 0x0e;
const L_SEND_COUNTER: usize = 0x10;
const L_SEND_CRC: usize = 0x12;
const L_SEND_SIZE: usize = 0x14;
const L_RECV_BUFFER: usize = 0x18;
const L_SEND_BUFFER: usize = 0x1c;
const L_RECV_FUNC: usize = 0x20;
const L_SEND_FUNC: usize = 0x24;

type LinkFunc = fn(crate::global::Link<u8>) -> u32;

/// `struct SendRecvHeader { u16 ident, crc, size; }`. Six used bytes, but
/// APCS rounds it to eight and `sizeof` is what goes over the link.
#[repr(C, align(4))]
#[derive(Default)]
struct SendRecvHeader {
    ident: u16,
    crc: u16,
    size: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SendRecvHeader {}
const HEADER_SIZE: u16 = 8;

/// `SendBlock` with this module's view of its types.
#[inline]
fn SendBlock(a0: u8, a1: crate::global::View<'_, u8>, a2: u16) -> u8 {
    {
        crate::link::SendBlock(
            a0,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(a1.as_ptr())
            },
            a2,
        )
    }
}

#[inline]
fn u8_at(link: crate::global::Loan<'_, u8>, offset: usize) -> u8 {
    link.add(offset).read_volatile()
}

#[inline]
fn u16_at(link: crate::global::Loan<'_, u8>, offset: usize) -> u16 {
    link.add(offset).cast::<u16>().read_volatile()
}

#[inline]
fn set_u16(link: crate::global::Loan<'_, u8>, offset: usize, value: u16) {
    {
        link.add(offset).cast::<u16>().write_volatile(value)
    };
}

#[inline]
fn state(link: crate::global::Loan<'_, u8>) -> i32 {
    link.add(L_STATE).cast::<i32>().read_volatile()
}

#[inline]
fn set_state(link: crate::global::Loan<'_, u8>, value: i32) {
    {
        link.add(L_STATE).cast::<i32>().write_volatile(value)
    };
}

#[inline]
fn ptr_at(link: crate::global::Loan<'_, u8>, offset: usize) -> crate::global::Link<u8> {
    link.add(offset).cast::<crate::global::Link<u8>>().read()
}

#[unsafe(no_mangle)]
pub fn MysteryGiftLink_Recv(link: crate::global::Link<u8>) -> u32 {
    let func = { link.add(L_RECV_FUNC).cast::<LinkFunc>().read() };
    func(link)
}

#[unsafe(no_mangle)]
pub fn MysteryGiftLink_Send(link: crate::global::Link<u8>) -> u32 {
    let func = { link.add(L_SEND_FUNC).cast::<LinkFunc>().read() };
    func(link)
}

#[unsafe(no_mangle)]
pub fn MysteryGiftLink_Init(
    link: crate::global::Loan<'_, u8>,
    send_player_id: u32,
    recv_player_id: u32,
) {
    link.add(L_SEND_PLAYER_ID)
        .write_volatile(send_player_id as u8);
    link.add(L_RECV_PLAYER_ID)
        .write_volatile(recv_player_id as u8);
    {
        set_state(link, 0)
    };
    for offset in [
        L_SEND_CRC,
        L_SEND_SIZE,
        L_SEND_COUNTER,
        L_RECV_CRC,
        L_RECV_SIZE,
        L_RECV_COUNTER,
    ] {
        {
            set_u16(link, offset, 0)
        };
    }
    link.add(L_SEND_BUFFER)
        .cast::<crate::global::Rom<u8>>()
        .write(crate::global::Rom::NULL);
    link.add(L_RECV_BUFFER)
        .cast::<crate::global::Link<u8>>()
        .write(crate::global::Link::NULL);
    link.add(L_SEND_FUNC).cast::<LinkFunc>().write(mgl_send);
    link.add(L_RECV_FUNC).cast::<LinkFunc>().write(mgl_receive);
}

#[unsafe(no_mangle)]
pub fn MysteryGiftLink_InitSend(
    link: crate::global::Link<u8>,
    ident: u32,
    src: crate::global::Rom<u8>,
    size: u32,
) {
    {
        set_state(link, 0)
    };
    {
        set_u16(link, L_SEND_IDENT, ident as u16)
    };
    {
        set_u16(link, L_SEND_COUNTER, 0)
    };
    {
        set_u16(link, L_SEND_CRC, 0)
    };
    // A zero size means "the whole buffer".
    let size = if size != 0 { size } else { MG_LINK_BUFFER_SIZE };
    {
        set_u16(link, L_SEND_SIZE, size as u16)
    };
    link.add(L_SEND_BUFFER)
        .cast::<crate::global::Rom<u8>>()
        .write(src);
}

#[unsafe(no_mangle)]
pub fn MysteryGiftLink_InitRecv(
    link: crate::global::Link<u8>,
    ident: u32,
    dest: crate::global::Link<u8>,
) {
    {
        set_state(link, 0)
    };
    {
        set_u16(link, L_RECV_IDENT, ident as u16)
    };
    {
        set_u16(link, L_RECV_COUNTER, 0)
    };
    {
        set_u16(link, L_RECV_CRC, 0)
    };
    {
        set_u16(link, L_RECV_SIZE, 0)
    };
    link.add(L_RECV_BUFFER)
        .cast::<crate::global::Link<u8>>()
        .write(dest);
}

#[inline]
fn receive_block(player_id: u8, dest: crate::global::Loan<'_, u8>, size: usize) {
    let src = {
        crate::global::Loan::to(crate::gl!(&@at crate::link::gBlockRecvBuffer;))
            .cast::<u8>()
            .add(player_id as usize * BLOCK_BUFFER_SIZE)
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(src.ptr(), dest.ptr(), size)
        }
    };
}

#[inline]
fn has_received(player_id: u8) -> bool {
    ({ GetBlockReceivedStatus() } >> player_id) & 1 != 0
}

fn mgl_receive(link: crate::global::Loan<'_, u8>) -> u32 {
    let player = { u8_at(link, L_RECV_PLAYER_ID) };

    match { state(link) } {
        0 => {
            if !{ has_received(player) } {
                return 0;
            }
            let mut header = SendRecvHeader::default();
            {
                receive_block(
                    player,
                    crate::global::Loan::of(&mut header).cast(),
                    HEADER_SIZE as usize,
                )
            };
            {
                set_u16(link, L_RECV_SIZE, header.size)
            };
            {
                set_u16(link, L_RECV_CRC, header.crc)
            };

            if u32::from(header.size) > MG_LINK_BUFFER_SIZE || { u16_at(link, L_RECV_IDENT) }
                != header.ident
            {
                {
                    LinkRfu_FatalError()
                };
                return 0;
            }

            {
                set_u16(link, L_RECV_COUNTER, 0)
            };
            {
                ResetBlockReceivedFlag(player)
            };
            {
                set_state(link, 1)
            };
        }
        1 => {
            if !{ has_received(player) } {
                return 0;
            }
            let counter = { u16_at(link, L_RECV_COUNTER) };
            let offset = u32::from(counter) * BLOCK_PAYLOAD;
            let remaining = u32::from(u16_at(link, L_RECV_SIZE)).wrapping_sub(offset);
            let dest = { ptr_at(link, L_RECV_BUFFER).add(offset as usize) };

            // The last block carries whatever is left; earlier ones are full.
            if remaining <= BLOCK_PAYLOAD {
                {
                    receive_block(player, dest, remaining as usize)
                };
                {
                    set_u16(link, L_RECV_COUNTER, counter.wrapping_add(1))
                };
                {
                    set_state(link, 2)
                };
            } else {
                {
                    receive_block(player, dest, BLOCK_PAYLOAD as usize)
                };
                {
                    set_u16(link, L_RECV_COUNTER, counter.wrapping_add(1))
                };
            }
            {
                ResetBlockReceivedFlag(player)
            };
        }
        2 => {
            let buffer = { ptr_at(link, L_RECV_BUFFER) };
            let size = u32::from(u16_at(link, L_RECV_SIZE));
            if { CalcCRC16WithTable(buffer.rom(), size) } != { u16_at(link, L_RECV_CRC) } {
                {
                    LinkRfu_FatalError()
                };
                return 0;
            }
            {
                set_state(link, 0)
            };
            return 1;
        }
        _ => {}
    }

    0
}

fn mgl_send(link: crate::global::Loan<'_, u8>) -> u32 {
    let player = { u8_at(link, L_SEND_PLAYER_ID) };
    let buffer = { ptr_at(link, L_SEND_BUFFER) };
    let size = { u16_at(link, L_SEND_SIZE) };

    match { state(link) } {
        0 => {
            if { IsLinkTaskFinished() } == 0 {
                return 0;
            }
            let header = SendRecvHeader {
                ident: { u16_at(link, L_SEND_IDENT) },
                size,
                crc: { CalcCRC16WithTable(buffer.rom(), u32::from(size)) },
            };
            {
                set_u16(link, L_SEND_CRC, header.crc)
            };
            {
                set_u16(link, L_SEND_COUNTER, 0)
            };
            {
                SendBlock(
                    0,
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new((&raw const header).cast())
                    },
                    HEADER_SIZE,
                )
            };
            {
                set_state(link, 1)
            };
        }
        1 => {
            if { IsLinkTaskFinished() } == 0 || !{ has_received(player) } {
                return 0;
            }
            {
                ResetBlockReceivedFlag(player)
            };
            let counter = { u16_at(link, L_SEND_COUNTER) };
            let offset = BLOCK_PAYLOAD * u32::from(counter);
            let remaining = u32::from(size).wrapping_sub(offset);
            let src = { buffer.add(offset as usize) };

            if remaining <= BLOCK_PAYLOAD {
                {
                    SendBlock(0, src.rom(), remaining as u16)
                };
                {
                    set_u16(link, L_SEND_COUNTER, counter.wrapping_add(1))
                };
                {
                    set_state(link, 2)
                };
            } else {
                {
                    SendBlock(0, src.rom(), BLOCK_PAYLOAD as u16)
                };
                {
                    set_u16(link, L_SEND_COUNTER, counter.wrapping_add(1))
                };
            }
        }
        2 => {
            if { IsLinkTaskFinished() } == 0 {
                return 0;
            }
            if { CalcCRC16WithTable(buffer.rom(), u32::from(size)) } != { u16_at(link, L_SEND_CRC) }
            {
                {
                    LinkRfu_FatalError()
                };
            } else {
                {
                    set_state(link, 3)
                };
            }
        }
        3 => {
            if has_received(player) {
                {
                    ResetBlockReceivedFlag(player)
                };
                {
                    set_state(link, 0)
                };
                return 1;
            }
        }
        _ => {}
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_is_padded_to_eight_bytes_like_apcs() {
        assert_eq!(core::mem::size_of::<SendRecvHeader>(), HEADER_SIZE as usize);
    }

    #[test]
    fn link_field_offsets_match_the_arm_structure() {
        assert_eq!(L_RECV_BUFFER, 0x18);
        assert_eq!(L_SEND_FUNC + 4, 0x28);
    }

    #[test]
    fn a_full_buffer_takes_five_blocks() {
        // 1024 bytes in 252-byte blocks: four full and a 16-byte tail.
        let blocks = MG_LINK_BUFFER_SIZE.div_ceil(BLOCK_PAYLOAD);
        assert_eq!(blocks, 5);
    }
}
