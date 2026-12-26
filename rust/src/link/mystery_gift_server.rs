//! The Mystery Gift server: the sending side of a Wonder Card or Wonder News
//! exchange. It runs a script of commands from ROM, which may jump to other
//! scripts, and drives the link protocol.

use crate::ffi::{AllocZeroed, Free};
use crate::mystery_gift_link::{
    MysteryGiftLink_Init, MysteryGiftLink_InitRecv, MysteryGiftLink_InitSend, MysteryGiftLink_Recv,
    MysteryGiftLink_Send,
};

const MG_LINK_BUFFER_SIZE: u32 = 0x400;

const FUNC_INIT: u32 = 0;
const FUNC_DONE: u32 = 1;
const FUNC_RECV: u32 = 2;
const FUNC_SEND: u32 = 3;
const FUNC_RUN: u32 = 4;

const SVR_RET_INIT: u32 = 0;
const SVR_RET_ACTIVE: u32 = 1;
const SVR_RET_END: u32 = 3;

const SVR_RETURN: u32 = 0x00;
const SVR_SEND: u32 = 0x01;
const SVR_RECV: u32 = 0x02;
const SVR_GOTO: u32 = 0x03;
const SVR_GOTO_IF_EQ: u32 = 0x04;
const SVR_COPY_GAME_DATA: u32 = 0x05;
const SVR_CHECK_GAME_DATA_CARD: u32 = 0x06;
const SVR_CHECK_EXISTING_CARD: u32 = 0x07;
const SVR_READ_RESPONSE: u32 = 0x08;
const SVR_CHECK_EXISTING_STAMPS: u32 = 0x09;
const SVR_GET_CARD_STAT: u32 = 0x0a;
const SVR_CHECK_QUESTIONNAIRE: u32 = 0x0b;
const SVR_COMPARE: u32 = 0x0c;
const SVR_LOAD_CARD: u32 = 0x0d;
const SVR_LOAD_NEWS: u32 = 0x0e;
const SVR_LOAD_RAM_SCRIPT: u32 = 0x0f;
const SVR_LOAD_STAMP: u32 = 0x10;
const SVR_LOAD_UNK_2: u32 = 0x11;
const SVR_LOAD_CLIENT_SCRIPT: u32 = 0x12;
const SVR_LOAD_EREADER_TRAINER: u32 = 0x13;
const SVR_LOAD_MSG: u32 = 0x14;
const SVR_COPY_STAMP: u32 = 0x15;
const SVR_COPY_CARD: u32 = 0x16;
const SVR_COPY_NEWS: u32 = 0x17;
const SVR_SET_RAM_SCRIPT: u32 = 0x18;
const SVR_SET_CLIENT_SCRIPT: u32 = 0x19;
const SVR_COPY_SAVED_CARD: u32 = 0x1a;
const SVR_COPY_SAVED_NEWS: u32 = 0x1b;
const SVR_COPY_SAVED_RAM_SCRIPT: u32 = 0x1c;
const SVR_LOAD_UNK_1: u32 = 0x1d;
const SVR_CHECK_GAME_DATA_NEWS: u32 = 0x1e;

const MG_LINKID_CLIENT_SCRIPT: u32 = 0x10;
const MG_LINKID_DYNAMIC_MSG: u32 = 0x15;
const MG_LINKID_CARD: u32 = 0x16;
const MG_LINKID_NEWS: u32 = 0x17;
const MG_LINKID_STAMP: u32 = 0x18;
const MG_LINKID_RAM_SCRIPT: u32 = 0x19;
const MG_LINKID_EREADER_TRAINER: u32 = 0x1a;
const MG_LINKID_UNK_1: u32 = 0x1b;
const MG_LINKID_UNK_2: u32 = 0x1c;

const WONDER_CARD_SIZE: u32 = 0x14c;
const WONDER_NEWS_SIZE: u32 = 0x1bc;
const LINK_GAME_DATA_SIZE: u32 = 100;
const EREADER_TRAINER_SIZE: u32 = 0xbc;

/// `struct MysteryGiftServer`, 96 bytes.
const S_SIZE: u32 = 0x60;
const S_UNUSED: usize = 0x00;
const S_PARAM: usize = 0x04;
const S_FUNC_ID: usize = 0x08;
const S_CMDIDX: usize = 0x0c;
const S_SCRIPT: usize = 0x10;
const S_RECV_BUFFER: usize = 0x14;
const S_CARD: usize = 0x18;
const S_NEWS: usize = 0x1c;
const S_LINK_GAME_DATA: usize = 0x20;
const S_RAM_SCRIPT: usize = 0x24;
const S_RAM_SCRIPT_SIZE: usize = 0x28;
const S_CLIENT_SCRIPT: usize = 0x2c;
const S_CLIENT_SCRIPT_SIZE: usize = 0x30;
const S_STAMP: usize = 0x34;
const S_LINK: usize = 0x38;
/// `struct MysteryGiftServerCmd { u32 instr; u32 parameter; const void *ptr; }`
const CMD_SIZE: usize = 12;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SERVER: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

/// `MysteryGift_ValidateLinkGameData` with this module's view of its types.
#[inline]
fn MysteryGift_ValidateLinkGameData(a0: crate::global::View<'_, u8>, a1: u32) -> u32 {
    {
        crate::mystery_gift::MysteryGift_ValidateLinkGameData(
            crate::global::cell(a0.as_ptr().cast()),
            a1,
        )
    }
}
/// `MysteryGift_CompareCardFlags` with this module's view of its types.
#[inline]
fn MysteryGift_CompareCardFlags(
    a0: crate::global::View<'_, u16>,
    a1: crate::global::View<'_, u8>,
    a2: crate::global::View<'_, u8>,
) -> u32 {
    {
        crate::mystery_gift::MysteryGift_CompareCardFlags(
            a0.link().cast(),
            crate::global::cell(a1.as_ptr().cast()),
            a2.link(),
        )
    }
}
/// `MysteryGift_CheckStamps` with this module's view of its types.
#[inline]
fn MysteryGift_CheckStamps(
    a0: crate::global::View<'_, u16>,
    a1: crate::global::View<'_, u8>,
    a2: crate::global::View<'_, u8>,
) -> u32 {
    {
        crate::mystery_gift::MysteryGift_CheckStamps(
            a0.link().cast(),
            crate::global::cell(a1.as_ptr().cast()),
            a2.link(),
        )
    }
}
/// `MysteryGift_DoesQuestionnaireMatch` with this module's view of its types.
#[inline]
fn MysteryGift_DoesQuestionnaireMatch(
    a0: crate::global::View<'_, u8>,
    a1: crate::global::View<'_, u16>,
) -> u32 {
    {
        crate::mystery_gift::MysteryGift_DoesQuestionnaireMatch(
            crate::global::cell(a0.as_ptr().cast()),
            a1.link().cast(),
        )
    }
}
/// `MysteryGift_GetCardStatFromLinkData` with this module's view of its types.
#[inline]
fn MysteryGift_GetCardStatFromLinkData(a0: crate::global::View<'_, u8>, a1: u32) -> u16 {
    {
        crate::mystery_gift::MysteryGift_GetCardStatFromLinkData(
            crate::global::cell(a0.as_ptr().cast()),
            a1,
        )
    }
}
/// `GetSavedWonderCard` with this module's view of its types.
#[inline]
fn GetSavedWonderCard() -> crate::global::Link<u8> {
    // SAFETY: a global.
    crate::mystery_gift::GetSavedWonderCard().cast()
}
/// `GetSavedWonderNews` with this module's view of its types.
#[inline]
fn GetSavedWonderNews() -> crate::global::Link<u8> {
    // SAFETY: a global.
    crate::mystery_gift::GetSavedWonderNews().cast()
}
/// `DisableWonderCardSending` with this module's view of its types.
#[inline]
fn DisableWonderCardSending(a0: crate::global::Loan<'_, u8>) {
    {
        crate::mystery_gift::DisableWonderCardSending(a0.seen());
    }
}
/// `GetSavedRamScriptIfValid` with this module's view of its types.
#[inline]
fn GetSavedRamScriptIfValid() -> crate::global::Link<u8> {
    crate::script::GetSavedRamScriptIfValid().cast()
}

#[inline]
fn field(server: crate::global::Loan<'_, u8>, offset: usize) -> u32 {
    server.add(offset).cast::<u32>().read_volatile()
}

#[inline]
fn set_field(server: crate::global::Loan<'_, u8>, offset: usize, value: u32) {
    {
        server.add(offset).cast::<u32>().write_volatile(value)
    };
}

#[inline]
fn ptr_field(server: crate::global::Loan<'_, u8>, offset: usize) -> crate::global::Link<u8> {
    server.add(offset).cast::<crate::global::Link<u8>>().read()
}

#[inline]
fn set_ptr_field(server: crate::global::Link<u8>, offset: usize, value: crate::global::Rom<u8>) {
    server
        .add(offset)
        .cast::<crate::global::Rom<u8>>()
        .write(value);
}

#[inline]
fn link(server: crate::global::Link<u8>) -> crate::global::Link<u8> {
    server.at(S_LINK)
}

/// A command's pointer overrides the server's own buffer when it is set.
#[inline]
fn send_data<'a>(
    dynamic: crate::global::View<'a, u8>,
    default: crate::global::View<'a, u8>,
) -> crate::global::View<'a, u8> {
    if dynamic.is_null() { default } else { dynamic }
}

/// Orders two pointers: 0 if `b < a`, 1 if equal, 2 if `b > a`.
#[inline]
fn compare(a: crate::global::View<'_, u8>, b: crate::global::View<'_, u8>) -> u32 {
    if (b.as_ptr() as usize) < (a.as_ptr() as usize) {
        0
    } else if b == a {
        1
    } else {
        2
    }
}

fn create(script: crate::global::Rom<u8>) {
    let server = { AllocZeroed(S_SIZE) };
    {
        crate::global::Loan::to(crate::gl!(&SERVER)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(server)
        })
    };
    {
        server_init(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(server)
            },
            script,
            0,
            1,
        )
    };
}

#[unsafe(no_mangle)]
pub fn MysterGiftServer_CreateForNews() {
    {
        create(crate::global::Rom::of(crate::c::view::<u8, _>(
            &crate::data::mystery_gift_scripts::gMysteryGiftServerScript_SendWonderNews,
        )))
    };
}

#[unsafe(no_mangle)]
pub fn MysterGiftServer_CreateForCard() {
    {
        create(crate::global::Rom::of(crate::c::view::<u8, _>(
            &crate::data::mystery_gift_scripts::gMysteryGiftServerScript_SendWonderCard,
        )))
    };
}

#[unsafe(no_mangle)]
pub fn MysterGiftServer_Run(mut end_val: crate::global::Loan<'_, u16>) -> u32 {
    let server = { crate::global::Loan::to(crate::gl!(&SERVER)).read() };
    if server.is_null() {
        return SVR_RET_END;
    }

    let result = { call_func(server) };
    if result == SVR_RET_END {
        {
            *end_val = field(server, S_PARAM) as u16
        };
        {
            server_free(server)
        };
        {
            Free(server.ptr())
        };
        {
            crate::global::Loan::to(crate::gl!(&SERVER)).write(crate::global::Link::NULL)
        };
    }
    result
}

fn server_init(
    server: crate::global::Link<u8>,
    script: crate::global::Rom<u8>,
    send_player_id: u32,
    recv_player_id: u32,
) {
    {
        set_field(server, S_UNUSED, 0)
    };
    {
        set_field(server, S_FUNC_ID, FUNC_INIT)
    };
    for (offset, size) in [
        (S_CARD, WONDER_CARD_SIZE),
        (S_NEWS, WONDER_NEWS_SIZE),
        (S_RECV_BUFFER, MG_LINK_BUFFER_SIZE),
        (S_LINK_GAME_DATA, LINK_GAME_DATA_SIZE),
    ] {
        let allocation = { AllocZeroed(size) };
        {
            set_ptr_field(server, offset, unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(allocation)
            })
        };
    }
    {
        set_ptr_field(server, S_SCRIPT, script)
    };
    {
        set_field(server, S_CMDIDX, 0)
    };
    {
        MysteryGiftLink_Init(link(server), send_player_id, recv_player_id)
    };
}

fn server_free(server: crate::global::Loan<'_, u8>) {
    for offset in [S_CARD, S_NEWS, S_RECV_BUFFER, S_LINK_GAME_DATA] {
        {
            Free((ptr_field(server, offset)).ptr())
        };
    }
}

#[inline]
fn init_send(server: crate::global::Link<u8>, ident: u32, src: crate::global::Rom<u8>, size: u32) {
    {
        MysteryGiftLink_InitSend(link(server), ident, src, size)
    };
}

#[inline]
fn copy(src: crate::global::View<'_, u8>, dest: crate::global::Loan<'_, u8>, size: u32) {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(src.as_ptr(), dest.ptr(), size as usize)
        }
    };
}

fn server_run(server: crate::global::Link<u8>) -> u32 {
    let index = { field(server, S_CMDIDX) };
    let cmd = { ptr_field(server, S_SCRIPT).add(index as usize * CMD_SIZE) };
    {
        set_field(server, S_CMDIDX, index.wrapping_add(1))
    };

    let instr = { cmd.cast::<u32>().read() };
    let parameter = { cmd.add(4).cast::<u32>().read() };
    let ptr = { cmd.add(8).cast::<crate::global::Rom<u8>>().read() };

    let recv = { ptr_field(server, S_RECV_BUFFER) };
    let card = { ptr_field(server, S_CARD) };
    let news = { ptr_field(server, S_NEWS) };
    let game_data = { ptr_field(server, S_LINK_GAME_DATA) };
    let stamp = { server.add(S_STAMP) };

    match instr {
        SVR_RETURN => {
            {
                set_field(server, S_FUNC_ID, FUNC_DONE)
            };
            // Becomes the endVal handed back by MysterGiftServer_Run.
            {
                set_field(server, S_PARAM, parameter)
            };
        }
        SVR_SEND => set_field(server, S_FUNC_ID, FUNC_SEND),
        SVR_RECV => {
            {
                MysteryGiftLink_InitRecv(link(server), parameter, recv)
            };
            {
                set_field(server, S_FUNC_ID, FUNC_RECV)
            };
        }
        SVR_GOTO => {
            {
                set_field(server, S_CMDIDX, 0)
            };
            {
                set_ptr_field(server, S_SCRIPT, ptr)
            };
        }
        SVR_COPY_GAME_DATA => copy(recv.rom(), game_data, LINK_GAME_DATA_SIZE),
        SVR_CHECK_GAME_DATA_CARD => {
            let valid = { MysteryGift_ValidateLinkGameData(game_data.rom(), 0) };
            {
                set_field(server, S_PARAM, valid)
            };
        }
        SVR_CHECK_GAME_DATA_NEWS => {
            let valid = { MysteryGift_ValidateLinkGameData(game_data.rom(), 1) };
            {
                set_field(server, S_PARAM, valid)
            };
        }
        SVR_GOTO_IF_EQ => {
            if { field(server, S_PARAM) } == parameter {
                {
                    set_field(server, S_CMDIDX, 0)
                };
                {
                    set_ptr_field(server, S_SCRIPT, ptr)
                };
            }
        }
        SVR_CHECK_EXISTING_CARD => {
            let data = send_data(
                {
                    /* SAFETY: a local, which `unsafe` doesn't keep. */
                    ptr
                },
                card.rom(),
            );
            let result = { MysteryGift_CompareCardFlags(data.cast(), game_data.rom(), data) };
            {
                set_field(server, S_PARAM, result)
            };
        }
        SVR_READ_RESPONSE => {
            let response = { recv.cast::<u32>().read() };
            {
                set_field(server, S_PARAM, response)
            };
        }
        SVR_CHECK_EXISTING_STAMPS => {
            let data = send_data(
                {
                    /* SAFETY: a local, which `unsafe` doesn't keep. */
                    ptr
                },
                stamp.rom(),
            );
            let result = { MysteryGift_CheckStamps(data.cast(), game_data.rom(), data) };
            {
                set_field(server, S_PARAM, result)
            };
        }
        SVR_GET_CARD_STAT => {
            let stat = { MysteryGift_GetCardStatFromLinkData(game_data.rom(), parameter) };
            {
                set_field(server, S_PARAM, u32::from(stat))
            };
        }
        SVR_CHECK_QUESTIONNAIRE => {
            let matches = { MysteryGift_DoesQuestionnaireMatch(game_data.rom(), ptr.cast()) };
            {
                set_field(server, S_PARAM, matches)
            };
        }
        SVR_COMPARE => {
            let received = { recv.cast::<crate::global::Rom<u8>>().read() };
            {
                set_field(server, S_PARAM, compare(ptr, received))
            };
        }
        SVR_LOAD_NEWS => init_send(
            server,
            MG_LINKID_NEWS,
            send_data(ptr, news.rom()),
            WONDER_NEWS_SIZE,
        ),
        SVR_LOAD_CARD => init_send(
            server,
            MG_LINKID_CARD,
            send_data(ptr, card.rom()),
            WONDER_CARD_SIZE,
        ),
        SVR_LOAD_STAMP => init_send(server, MG_LINKID_STAMP, send_data(ptr, stamp.rom()), 4),
        SVR_LOAD_RAM_SCRIPT => {
            if ptr.is_null() {
                {
                    init_send(
                        server,
                        MG_LINKID_RAM_SCRIPT,
                        ptr_field(server, S_RAM_SCRIPT).rom(),
                        field(server, S_RAM_SCRIPT_SIZE),
                    )
                };
            } else {
                {
                    init_send(server, MG_LINKID_RAM_SCRIPT, ptr, parameter)
                };
            }
        }
        SVR_LOAD_CLIENT_SCRIPT => {
            if ptr.is_null() {
                {
                    init_send(
                        server,
                        MG_LINKID_CLIENT_SCRIPT,
                        ptr_field(server, S_CLIENT_SCRIPT).rom(),
                        field(server, S_CLIENT_SCRIPT_SIZE),
                    )
                };
            } else {
                {
                    init_send(server, MG_LINKID_CLIENT_SCRIPT, ptr, parameter)
                };
            }
        }
        SVR_LOAD_EREADER_TRAINER => {
            init_send(server, MG_LINKID_EREADER_TRAINER, ptr, EREADER_TRAINER_SIZE)
        }
        SVR_LOAD_MSG => init_send(server, MG_LINKID_DYNAMIC_MSG, ptr, parameter),
        SVR_LOAD_UNK_2 => init_send(server, MG_LINKID_UNK_2, ptr, parameter),
        SVR_COPY_CARD => copy(ptr, card, WONDER_CARD_SIZE),
        SVR_COPY_NEWS => copy(ptr, news, WONDER_NEWS_SIZE),
        SVR_COPY_STAMP => {
            let value = { ptr.cast::<u32>().read() };
            {
                set_field(server, S_STAMP, value)
            };
        }
        SVR_SET_RAM_SCRIPT => {
            {
                set_ptr_field(server, S_RAM_SCRIPT, ptr)
            };
            {
                set_field(server, S_RAM_SCRIPT_SIZE, parameter)
            };
        }
        SVR_SET_CLIENT_SCRIPT => {
            {
                set_ptr_field(server, S_CLIENT_SCRIPT, ptr)
            };
            {
                set_field(server, S_CLIENT_SCRIPT_SIZE, parameter)
            };
        }
        SVR_COPY_SAVED_CARD => {
            {
                copy(GetSavedWonderCard().rom(), card, WONDER_CARD_SIZE)
            };
            {
                DisableWonderCardSending(card)
            };
        }
        SVR_COPY_SAVED_NEWS => copy(GetSavedWonderNews().rom(), news, WONDER_NEWS_SIZE),
        SVR_COPY_SAVED_RAM_SCRIPT => {
            set_ptr_field(server, S_RAM_SCRIPT, GetSavedRamScriptIfValid().rom())
        }
        SVR_LOAD_UNK_1 => init_send(server, MG_LINKID_UNK_1, ptr, parameter),
        _ => {}
    }

    SVR_RET_ACTIVE
}

fn call_func(server: crate::global::Link<u8>) -> u32 {
    match { field(server, S_FUNC_ID) } {
        FUNC_INIT => {
            {
                set_field(server, S_FUNC_ID, FUNC_RUN)
            };
            SVR_RET_INIT
        }
        FUNC_DONE => SVR_RET_END,
        FUNC_RECV => {
            if { MysteryGiftLink_Recv(link(server)) } != 0 {
                {
                    set_field(server, S_FUNC_ID, FUNC_RUN)
                };
            }
            SVR_RET_ACTIVE
        }
        FUNC_SEND => {
            if { MysteryGiftLink_Send(link(server)) } != 0 {
                {
                    set_field(server, S_FUNC_ID, FUNC_RUN)
                };
            }
            SVR_RET_ACTIVE
        }
        FUNC_RUN => server_run(server),
        _ => SVR_RET_ACTIVE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_layout_matches_the_arm_structure() {
        assert_eq!(S_LINK + 40, S_SIZE as usize);
        assert_eq!(CMD_SIZE, 12);
    }

    #[test]
    fn pointer_comparison_follows_the_original_ordering() {
        let data = [0u8; 4];
        let a = data.as_ptr();
        let b = unsafe { a.add(1) };
        assert_eq!(
            compare(unsafe { crate::global::Rom::new(b) }, unsafe {
                crate::global::Rom::new(a)
            }),
            0
        );
        assert_eq!(
            compare(unsafe { crate::global::Rom::new(a) }, unsafe {
                crate::global::Rom::new(a)
            }),
            1
        );
        assert_eq!(
            compare(unsafe { crate::global::Rom::new(a) }, unsafe {
                crate::global::Rom::new(b)
            }),
            2
        );
    }

    #[test]
    fn a_null_command_pointer_falls_back_to_the_default() {
        let (mut fallback, mut override_) = (1u8, 2u8);
        let fallback = crate::global::Loan::of(&mut fallback).rom();
        let override_ = crate::global::Loan::of(&mut override_).rom();
        assert_eq!(send_data(crate::global::Rom::NULL, fallback), fallback);
        assert_eq!(send_data(override_, fallback), override_);
    }
}
