//! The Mystery Gift client. It runs a tiny script of commands, most of which
//! the server sends over the link, and reports back to the UI through its
//! return value.

use crate::battle_tower::ValidateEReaderTrainer;
use crate::ffi::{AllocZeroed, CpuSet, Free};
use crate::mystery_event_script::{
    InitMysteryEventScriptContext, RunMysteryEventScriptContextCommand,
};
use crate::mystery_gift_link::{
    MysteryGiftLink_Init, MysteryGiftLink_InitRecv, MysteryGiftLink_InitSend, MysteryGiftLink_Recv,
    MysteryGiftLink_Send,
};
use crate::overworld::GetGameStat;

const MG_LINK_BUFFER_SIZE: u32 = 0x400;
const CLIENT_MAX_MSG_SIZE: u32 = 0x40;

// Client function states.
const FUNC_INIT: u32 = 0;
const FUNC_DONE: u32 = 1;
const FUNC_RECV: u32 = 2;
const FUNC_SEND: u32 = 3;
const FUNC_RUN: u32 = 4;
const FUNC_WAIT: u32 = 5;
const FUNC_RUN_MEVENT: u32 = 6;
const FUNC_RUN_BUFFER: u32 = 7;

// Return values seen by the UI.
const CLI_RET_INIT: u32 = 0;
const CLI_RET_ACTIVE: u32 = 1;
const CLI_RET_YES_NO: u32 = 2;
const CLI_RET_PRINT_MSG: u32 = 3;
const CLI_RET_ASK_TOSS: u32 = 4;
const CLI_RET_COPY_MSG: u32 = 5;
const CLI_RET_END: u32 = 6;

// Script instructions.
const CLI_NONE: u32 = 0x00;
const CLI_RETURN: u32 = 0x01;
const CLI_RECV: u32 = 0x02;
const CLI_SEND_LOADED: u32 = 0x03;
const CLI_COPY_RECV: u32 = 0x04;
const CLI_YES_NO: u32 = 0x05;
const CLI_COPY_RECV_IF_N: u32 = 0x06;
const CLI_COPY_RECV_IF: u32 = 0x07;
const CLI_LOAD_GAME_DATA: u32 = 0x08;
const CLI_SAVE_NEWS: u32 = 0x09;
const CLI_SAVE_CARD: u32 = 0x0a;
const CLI_PRINT_MSG: u32 = 0x0b;
const CLI_COPY_MSG: u32 = 0x0c;
const CLI_ASK_TOSS: u32 = 0x0d;
const CLI_LOAD_TOSS_RESPONSE: u32 = 0x0e;
const CLI_RUN_MEVENT_SCRIPT: u32 = 0x0f;
const CLI_SAVE_STAMP: u32 = 0x10;
const CLI_SAVE_RAM_SCRIPT: u32 = 0x11;
const CLI_RECV_EREADER_TRAINER: u32 = 0x12;
const CLI_SEND_STAT: u32 = 0x13;
const CLI_SEND_READY_END: u32 = 0x14;
const CLI_RUN_BUFFER_SCRIPT: u32 = 0x15;

const MG_LINKID_GAME_DATA: u32 = 0x11;
const MG_LINKID_GAME_STAT: u32 = 0x12;
const MG_LINKID_RESPONSE: u32 = 0x13;
const MG_LINKID_READY_END: u32 = 0x14;

const LINK_GAME_DATA_SIZE: u32 = 100;
const RAM_SCRIPT_DATA_SIZE: u16 = 1000;
/// `offsetof(struct SaveBlock2, frontier.ereaderTrainer)` and its size.
const SAVE2_EREADER_TRAINER: usize = 0xbec;
const EREADER_TRAINER_SIZE: usize = 0xbc;

/// `struct MysteryGiftClient`, 80 bytes.
const C_SIZE: u32 = 0x50;
const C_UNUSED: usize = 0x00;
const C_PARAM: usize = 0x04;
const C_FUNC_ID: usize = 0x08;
const C_FUNC_STATE: usize = 0x0c;
const C_CMDIDX: usize = 0x10;
const C_SEND_BUFFER: usize = 0x14;
const C_RECV_BUFFER: usize = 0x18;
const C_SCRIPT: usize = 0x1c;
const C_MSG: usize = 0x20;
const C_LINK: usize = 0x24;
const C_IS_WONDER_NEWS: usize = 0x4c;
/// `struct MysteryGiftClientCmd { u32 instr; u32 parameter; }`
const CMD_SIZE: usize = 8;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static CLIENT: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

/// `MysteryGift_LoadLinkGameData` with this module's view of its types.
#[inline]
fn MysteryGift_LoadLinkGameData(a0: crate::global::Loan<'_, u8>, a1: u32) {
    {
        crate::mystery_gift::MysteryGift_LoadLinkGameData(a0.cast(), a1);
    }
}
/// `SaveWonderCard` with this module's view of its types.
#[inline]
fn SaveWonderCard(a0: crate::global::View<'_, u8>) -> u32 {
    crate::mystery_gift::SaveWonderCard(a0.link().cast())
}
/// `SaveWonderNews` with this module's view of its types.
#[inline]
fn SaveWonderNews(a0: crate::global::View<'_, u8>) -> u32 {
    crate::mystery_gift::SaveWonderNews(crate::global::cell(a0.as_ptr().cast()))
}
/// `IsWonderNewsSameAsSaved` with this module's view of its types.
#[inline]
fn IsWonderNewsSameAsSaved(a0: crate::global::View<'_, u8>) -> u32 {
    crate::mystery_gift::IsWonderNewsSameAsSaved(a0.link().cast())
}
/// `MysteryGift_TrySaveStamp` with this module's view of its types.
#[inline]
fn MysteryGift_TrySaveStamp(a0: crate::global::View<'_, u16>) -> u32 {
    crate::mystery_gift::MysteryGift_TrySaveStamp(a0.link().cast())
}
/// `InitRamScript_NoObjectEvent` with this module's view of its types.
#[inline]
fn InitRamScript_NoObjectEvent(a0: crate::global::Loan<'_, u8>, a1: u16) {
    {
        crate::script::InitRamScript_NoObjectEvent(a0.rom().cast(), a1);
    }
}

#[inline]
fn field(client: crate::global::Loan<'_, u8>, offset: usize) -> u32 {
    client.add(offset).cast::<u32>().read_volatile()
}

#[inline]
fn set_field(client: crate::global::Loan<'_, u8>, offset: usize, value: u32) {
    {
        client.add(offset).cast::<u32>().write_volatile(value)
    };
}

#[inline]
fn buffer(client: crate::global::Loan<'_, u8>, offset: usize) -> crate::global::Link<u8> {
    client.add(offset).cast::<crate::global::Link<u8>>().read()
}

#[inline]
fn link(client: crate::global::Link<u8>) -> crate::global::Link<u8> {
    client.at(C_LINK)
}

#[inline]
fn go_to(client: crate::global::Loan<'_, u8>, func_id: u32) {
    {
        set_field(client, C_FUNC_ID, func_id)
    };
    {
        set_field(client, C_FUNC_STATE, 0)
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

#[unsafe(no_mangle)]
pub fn MysteryGiftClient_Create(is_wonder_news: u32) {
    let client = { AllocZeroed(C_SIZE) };
    {
        crate::global::Loan::to(crate::gl!(&CLIENT)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(client)
        })
    };
    {
        client_init(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(client)
            },
            1,
            0,
        )
    };
    {
        set_field(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(client)
            },
            C_IS_WONDER_NEWS,
            is_wonder_news,
        )
    };
}

#[unsafe(no_mangle)]
pub fn MysteryGiftClient_Run(mut end_val: crate::global::Loan<'_, u16>) -> u32 {
    let client = { crate::global::Loan::to(crate::gl!(&CLIENT)).read() };
    if client.is_null() {
        return CLI_RET_END;
    }

    let result = { call_func(client) };
    if result == CLI_RET_END {
        {
            *end_val = field(client, C_PARAM) as u16
        };
        {
            client_free(client)
        };
        {
            Free(client.ptr())
        };
        {
            crate::global::Loan::to(crate::gl!(&CLIENT)).write(crate::global::Link::NULL)
        };
    }
    result
}

#[unsafe(no_mangle)]
pub fn MysteryGiftClient_AdvanceState() {
    let client = { crate::global::Loan::to(crate::gl!(&CLIENT)).read() };
    let state = { field(client, C_FUNC_STATE) };
    {
        set_field(client, C_FUNC_STATE, state.wrapping_add(1))
    };
}

#[unsafe(no_mangle)]
pub fn MysteryGiftClient_GetMsg() -> crate::global::Link<u8> {
    buffer(crate::global::Loan::to(crate::gl!(&CLIENT)).read(), C_MSG)
}

#[unsafe(no_mangle)]
pub fn MysteryGiftClient_SetParam(value: u32) {
    {
        set_field(
            crate::global::Loan::to(crate::gl!(&CLIENT)).read(),
            C_PARAM,
            value,
        )
    };
}

fn client_init(client: crate::global::Link<u8>, send_player_id: u32, recv_player_id: u32) {
    {
        set_field(client, C_UNUSED, 0)
    };
    {
        go_to(client, FUNC_INIT)
    };
    for (offset, size) in [
        (C_SEND_BUFFER, MG_LINK_BUFFER_SIZE),
        (C_RECV_BUFFER, MG_LINK_BUFFER_SIZE),
        (C_SCRIPT, MG_LINK_BUFFER_SIZE),
        (C_MSG, CLIENT_MAX_MSG_SIZE),
    ] {
        let allocation = { AllocZeroed(size) };
        {
            client.add(offset).cast::<crate::global::Link<u8>>().write({
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(allocation)
                }
            })
        };
    }
    {
        MysteryGiftLink_Init(link(client), send_player_id, recv_player_id)
    };
}

fn client_free(client: crate::global::Loan<'_, u8>) {
    for offset in [C_SEND_BUFFER, C_RECV_BUFFER, C_SCRIPT, C_MSG] {
        {
            Free((buffer(client, offset)).ptr())
        };
    }
}

fn copy_recv_script(client: crate::global::Loan<'_, u8>) {
    {
        copy(
            buffer(client, C_RECV_BUFFER).rom(),
            buffer(client, C_SCRIPT),
            MG_LINK_BUFFER_SIZE,
        )
    };
    {
        set_field(client, C_CMDIDX, 0)
    };
}

fn init_send_word(client: crate::global::Link<u8>, ident: u32, word: u32) {
    let send = { buffer(client, C_SEND_BUFFER) };
    // CpuFill32(0, sendBuffer, MG_LINK_BUFFER_SIZE)
    let zero = 0u32;
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            CpuSet(
                (&raw const zero).cast(),
                send.ptr().cast(),
                0x0500_0000 | (MG_LINK_BUFFER_SIZE / 4),
            )
        }
    };
    {
        send.cast::<u32>().write(word)
    };
    {
        MysteryGiftLink_InitSend(link(client), ident, send.rom(), 4)
    };
}

fn client_run(client: crate::global::Link<u8>) -> u32 {
    let index = { field(client, C_CMDIDX) };
    let cmd = { buffer(client, C_SCRIPT).add(index as usize * CMD_SIZE) };
    {
        set_field(client, C_CMDIDX, index.wrapping_add(1))
    };
    let instr = { cmd.cast::<u32>().read() };
    let parameter = { cmd.add(4).cast::<u32>().read() };

    let recv = { buffer(client, C_RECV_BUFFER) };
    let send = { buffer(client, C_SEND_BUFFER) };
    let param = { field(client, C_PARAM) };

    match instr {
        CLI_NONE => {}
        CLI_RETURN => {
            // Becomes the endVal handed back by MysteryGiftClient_Run.
            {
                set_field(client, C_PARAM, parameter)
            };
            {
                go_to(client, FUNC_DONE)
            };
        }
        CLI_RECV => {
            {
                MysteryGiftLink_InitRecv(link(client), parameter, recv)
            };
            {
                go_to(client, FUNC_RECV)
            };
        }
        // Sends whatever has already been loaded.
        CLI_SEND_LOADED => go_to(client, FUNC_SEND),
        CLI_SEND_READY_END => {
            {
                MysteryGiftLink_InitSend(link(client), MG_LINKID_READY_END, send.rom(), 0)
            };
            {
                go_to(client, FUNC_SEND)
            };
        }
        CLI_SEND_STAT => {
            let stat = { GetGameStat(parameter as u8) };
            {
                init_send_word(client, MG_LINKID_GAME_STAT, stat)
            };
            {
                go_to(client, FUNC_SEND)
            };
        }
        CLI_COPY_RECV_IF_N => {
            if param == 0 {
                {
                    copy_recv_script(client)
                };
            }
        }
        CLI_COPY_RECV_IF => {
            if param == 1 {
                {
                    copy_recv_script(client)
                };
            }
        }
        CLI_COPY_RECV => copy_recv_script(client),
        CLI_YES_NO | CLI_PRINT_MSG | CLI_COPY_MSG => {
            {
                copy(recv.rom(), buffer(client, C_MSG), CLIENT_MAX_MSG_SIZE)
            };
            {
                go_to(client, FUNC_WAIT)
            };
            return match instr {
                CLI_YES_NO => CLI_RET_YES_NO,
                CLI_PRINT_MSG => CLI_RET_PRINT_MSG,
                _ => CLI_RET_COPY_MSG,
            };
        }
        CLI_ASK_TOSS => {
            {
                go_to(client, FUNC_WAIT)
            };
            return CLI_RET_ASK_TOSS;
        }
        CLI_LOAD_GAME_DATA => {
            {
                MysteryGift_LoadLinkGameData(send, field(client, C_IS_WONDER_NEWS))
            };
            {
                MysteryGiftLink_InitSend(
                    link(client),
                    MG_LINKID_GAME_DATA,
                    send.rom(),
                    LINK_GAME_DATA_SIZE,
                )
            };
        }
        // param was set by the toss prompt.
        CLI_LOAD_TOSS_RESPONSE => init_send_word(client, MG_LINKID_RESPONSE, param),
        CLI_SAVE_CARD => {
            {
                SaveWonderCard(recv.rom())
            };
        }
        CLI_SAVE_NEWS => {
            // Answers FALSE when saved, TRUE when it was a duplicate or invalid.
            if { IsWonderNewsSameAsSaved(recv.rom()) } == 0 {
                {
                    SaveWonderNews(recv.rom())
                };
                {
                    init_send_word(client, MG_LINKID_RESPONSE, 0)
                };
            } else {
                {
                    init_send_word(client, MG_LINKID_RESPONSE, 1)
                };
            }
        }
        CLI_RUN_MEVENT_SCRIPT => go_to(client, FUNC_RUN_MEVENT),
        CLI_SAVE_STAMP => {
            {
                MysteryGift_TrySaveStamp(recv.rom().cast())
            };
        }
        CLI_SAVE_RAM_SCRIPT => InitRamScript_NoObjectEvent(recv, RAM_SCRIPT_DATA_SIZE),
        CLI_RECV_EREADER_TRAINER => {
            let save2 = {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    (&raw const (*(crate::load_save::gSaveBlock2Ptr.as_ptr().cast_const())
                        .cast::<crate::global::Link<u8>>()
                        .cast_mut()))
                        .read()
                }
            };
            {
                copy(
                    recv.rom(),
                    save2.add(SAVE2_EREADER_TRAINER),
                    EREADER_TRAINER_SIZE as u32,
                )
            };
            {
                ValidateEReaderTrainer()
            };
        }
        CLI_RUN_BUFFER_SCRIPT => {
            {
                copy(
                    recv.rom(),
                    crate::global::Loan::to(
                        crate::gl!(&@at crate::decompress::gDecompressionBuffer;),
                    )
                    .cast::<u8>()
                    .cast(),
                    MG_LINK_BUFFER_SIZE,
                )
            };
            {
                go_to(client, FUNC_RUN_BUFFER)
            };
        }
        _ => {}
    }

    CLI_RET_ACTIVE
}

fn call_func(client: crate::global::Link<u8>) -> u32 {
    match { field(client, C_FUNC_ID) } {
        FUNC_INIT => {
            {
                copy(
                    crate::global::Rom::of(crate::c::view::<u8, _>(
                        &crate::data::mystery_gift_scripts::gMysteryGiftClientScript_Init,
                    )),
                    buffer(client, C_SCRIPT),
                    MG_LINK_BUFFER_SIZE,
                )
            };
            {
                set_field(client, C_CMDIDX, 0)
            };
            {
                go_to(client, FUNC_RUN)
            };
            CLI_RET_INIT
        }
        FUNC_DONE => CLI_RET_END,
        FUNC_RECV => {
            if { MysteryGiftLink_Recv(link(client)) } != 0 {
                {
                    go_to(client, FUNC_RUN)
                };
            }
            CLI_RET_ACTIVE
        }
        FUNC_SEND => {
            if { MysteryGiftLink_Send(link(client)) } != 0 {
                {
                    go_to(client, FUNC_RUN)
                };
            }
            CLI_RET_ACTIVE
        }
        FUNC_RUN => client_run(client),
        FUNC_WAIT => {
            // The UI advances funcState once the player has responded.
            if { field(client, C_FUNC_STATE) } != 0 {
                {
                    go_to(client, FUNC_RUN)
                };
            }
            CLI_RET_ACTIVE
        }
        FUNC_RUN_MEVENT => {
            match { field(client, C_FUNC_STATE) } {
                0 => {
                    {
                        InitMysteryEventScriptContext(buffer(client, C_RECV_BUFFER))
                    };
                    {
                        set_field(client, C_FUNC_STATE, 1)
                    };
                }
                1 => {
                    let status = { client.add(C_PARAM).cast::<u32>() };
                    if { RunMysteryEventScriptContextCommand(status) } == 0 {
                        {
                            go_to(client, FUNC_RUN)
                        };
                    }
                }
                _ => {}
            }
            CLI_RET_ACTIVE
        }
        FUNC_RUN_BUFFER => {
            // Executes code the server sent. This is how the original works:
            // the received buffer is jumped into as a Thumb function.
            type BufferScript = fn(
                crate::global::Link<u32>,
                crate::global::Link<u8>,
                crate::global::Link<u8>,
            ) -> u32;
            let entry =
                crate::global::Loan::to(crate::gl!(&@at crate::decompress::gDecompressionBuffer;))
                    .addr();
            let func: BufferScript = {
                unsafe {
                    /* SAFETY: a pointer of the same size, stored as a number. */
                    core::mem::transmute::<usize, BufferScript>(entry)
                }
            };
            let status = { client.add(C_PARAM).cast::<u32>() };
            let save1 = {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    (&raw const (*(crate::load_save::gSaveBlock1Ptr.as_ptr().cast_const())
                        .cast::<crate::global::Link<u8>>()
                        .cast_mut()))
                        .read()
                }
            };
            let save2 = {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    (&raw const (*(crate::load_save::gSaveBlock2Ptr.as_ptr().cast_const())
                        .cast::<crate::global::Link<u8>>()
                        .cast_mut()))
                        .read()
                }
            };
            if { func(status, save2, save1) } == 1 {
                {
                    go_to(client, FUNC_RUN)
                };
            }
            CLI_RET_ACTIVE
        }
        _ => CLI_RET_ACTIVE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_layout_matches_the_arm_structure() {
        // The link is 40 bytes, so isWonderNews follows it directly.
        assert_eq!(C_LINK + 40, C_IS_WONDER_NEWS);
        assert_eq!(C_IS_WONDER_NEWS + 4, C_SIZE as usize);
    }

    #[test]
    fn message_returns_are_distinct() {
        let all = [
            CLI_RET_INIT,
            CLI_RET_ACTIVE,
            CLI_RET_YES_NO,
            CLI_RET_PRINT_MSG,
            CLI_RET_ASK_TOSS,
            CLI_RET_COPY_MSG,
            CLI_RET_END,
        ];
        for i in 0..all.len() {
            assert_eq!(all[i], i as u32);
        }
    }
}
