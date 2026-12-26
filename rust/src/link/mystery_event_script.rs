//! The interpreter for Mystery Event scripts received over the link cable
//! (mystery_event_menu.rs). It reuses the field script engine with its own
//! command table; addresses inside the received script are relative to the
//! sender's base and get rebased onto our buffer.

use crate::battle_tower::ValidateEReaderTrainer;
use crate::berry::IsEnigmaBerryValid;
use crate::easy_chat::UnlockTrendySaying;
use crate::event_data::EnableNationalPokedex;
use crate::event_data::EnableResetRTC;
use crate::ffi::{POKEMON_SIZE, VarSet, gStringVar1, gStringVar2, gStringVar4};
use crate::gift_ribbon::GiveGiftRibbonToParty;
use crate::load_save::{gSaveBlock1Ptr, gSaveBlock2Ptr};
use crate::mail_data::ItemIsMail;
use crate::pokedex::GetSetPokedexFlag;
use crate::pokemon::CalculatePlayerPartyCount;
use crate::pokemon::SpeciesToNationalPokedexNum;
use crate::pokemon::gPlayerPartyCount;
use crate::pokemon_storage_system::CompactPartySlots;
use crate::string_util::{StringCompare, StringCopyN, StringExpandPlaceholders};
use crate::util::{CalcByteArraySum, CalcCRC16};

/// 0x1 in FireRed, 0x2 in LeafGreen, 0x80 in Ruby, 0x100 in Sapphire.
const VERSION_MASK: u32 = 1 << 9;

const MEVENT_STATUS_LOAD_OK: u32 = 0;
const MEVENT_STATUS_LOAD_ERROR: u32 = 1;
const MEVENT_STATUS_SUCCESS: u32 = 2;
const MEVENT_STATUS_FAILURE: u32 = 3;
const MEVENT_STATUS_FF: u8 = 0xff;

/// `struct ScriptContext`: `scriptPtr` at 8, `data[4]` at 0x64.
const SCRIPT_CONTEXT_SIZE: usize = 0x74;
const CTX_SCRIPT_PTR: usize = 0x08;
const CTX_DATA: usize = 0x64;
const SCRIPT_BASE: usize = 0;
const OFFSET: usize = 1;
const STATUS: usize = 2;
const VALID: usize = 3;

const SB1_RECORD_MIXING_GIFT: usize = 0x3b14;
const GIFT_SIZE: usize = 0x10;
const GIFT_CHECKSUM: usize = 0;
const GIFT_DATA: usize = 4;
const GIFT_DATA_SIZE: usize = 0x0c;
const SB1_ENIGMA_BERRY_NAME: usize = 0x31f8;
const BERRY_NAME_LENGTH: u8 = 6;
const VAR_ENIGMA_BERRY_AVAILABLE: u16 = 0x402d;
const MON_DATA_SPECIES_OR_EGG: i32 = 0x41;
const MON_DATA_HELD_ITEM: i32 = 0x0c;
const SPECIES_EGG: u16 = 0x19c;
const POKEMON_NAME_LENGTH: u8 = 10;
const MAIL_SIZE: usize = 0x24;
const PARTY_SIZE: u8 = 6;
const FLAG_SET_SEEN: u8 = 2;
const FLAG_SET_CAUGHT: u8 = 3;
const SB2_EREADER_TRAINER: usize = 0xbec;
const EREADER_TRAINER_SIZE: usize = 0xbc;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static CONTEXT: crate::global::Global<crate::ffi::Align4<[u8; SCRIPT_CONTEXT_SIZE]>> =
    crate::global::Global::new(crate::ffi::Align4([0; SCRIPT_CONTEXT_SIZE]));

/// `InitScriptContext` with this module's view of its types.
#[inline]
fn InitScriptContext(
    a0: crate::global::Link<u8>,
    a1: crate::global::Rom<u8>,
    a2: crate::global::Rom<u8>,
) {
    {
        crate::script::InitScriptContext(a0 as _, a1 as _, a2 as _);
    }
}
/// `SetupBytecodeScript` with this module's view of its types.
#[inline]
fn SetupBytecodeScript(a0: crate::global::Link<u8>, a1: crate::global::Rom<u8>) -> u8 {
    crate::script::SetupBytecodeScript(a0 as _, a1 as _)
}
/// `RunScriptCommand` with this module's view of its types.
#[inline]
fn RunScriptCommand(a0: crate::global::Link<u8>) -> u8 {
    crate::script::RunScriptCommand(a0 as _)
}
/// `StopScript` with this module's view of its types.
#[inline]
fn StopScript(a0: crate::global::Link<u8>) {
    {
        crate::script::StopScript(a0 as _);
    }
}
/// `ScriptReadWord` with this module's view of its types.
#[inline]
fn ScriptReadWord(a0: crate::global::Link<u8>) -> u32 {
    crate::script::ScriptReadWord(a0 as _)
}
/// `ScriptReadHalfword` with this module's view of its types.
#[inline]
fn ScriptReadHalfword(a0: crate::global::Link<u8>) -> u16 {
    crate::script::ScriptReadHalfword(a0 as _)
}
/// `RunScriptImmediately` with this module's view of its types.
#[inline]
fn RunScriptImmediately(a0: crate::global::Rom<u8>) {
    {
        crate::script::RunScriptImmediately(a0 as _);
    }
}
/// `SetEnigmaBerry` with this module's view of its types.
#[inline]
fn SetEnigmaBerry(a0: crate::global::Loan<'_, u8>) {
    {
        crate::berry::SetEnigmaBerry(a0 as _);
    }
}
/// `InitRamScript` with this module's view of its types.
#[inline]
fn InitRamScript(a0: crate::global::View<'_, u8>, a1: u16, a2: u8, a3: u8, a4: u8) -> u8 {
    crate::script::InitRamScript(a0 as _, a1, a2, a3, a4)
}
/// `GetMonData2` with this module's view of its types.
#[inline]
fn GetMonData2(a0: crate::global::Loan<'_, u8>, a1: i32) -> u32 {
    crate::pokemon::GetMonData2(a0.seen(), a1)
}
/// `GiveMailToMon` with this module's view of its types.
#[inline]
fn GiveMailToMon(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>) -> u8 {
    crate::mail_data::GiveMailToMon(a0 as _, a1 as _)
}

#[inline]
fn context() -> crate::global::Link<u8> {
    // SAFETY: a global.
    crate::global::Loan::to(crate::gl!(&CONTEXT)).cast()
}

#[inline]
fn data(ctx: crate::global::Link<u8>, index: usize) -> crate::global::Link<u32> {
    ctx.add(CTX_DATA + index * 4).cast()
}

/// `*ctx->scriptPtr++`
#[inline]
fn read_byte(ctx: crate::global::Loan<'_, u8>) -> u8 {
    let ptr = { ctx.add(CTX_SCRIPT_PTR).cast::<crate::global::Rom<u8>>() };
    let current = { ptr.read() };
    {
        ptr.write(current.wrapping_add(1))
    };
    current.read()
}

/// Reads a sender-relative address and rebases it onto our copy.
#[inline]
fn read_pointer(ctx: crate::global::Link<u8>) -> crate::global::Link<u8> {
    let raw = { ScriptReadWord(ctx) };
    let base = { data(ctx, SCRIPT_BASE).read() };
    let offset = { data(ctx, OFFSET).read() };
    {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(raw.wrapping_sub(offset).wrapping_add(base) as usize as *mut u8)
        }
    }
}

#[inline]
fn set_status(ctx: crate::global::Link<u8>, status: u32) {
    {
        data(ctx, STATUS).write(status)
    };
}

#[inline]
fn expand(message: crate::global::View<'_, u8>) {
    {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4)).cast(),
            message,
        )
    };
}

fn check_compatibility(unk0: u16, unk1: u32, unk2: u16, version: u32) -> bool {
    // 0x1 in English FRLG, 0x2 English RS, 0x4 German RS; then 0x1 FRLG / 0x4 RS.
    unk0 & 0x1 != 0 && unk1 & 0x1 != 0 && unk2 & 0x4 != 0 && version & VERSION_MASK != 0
}

fn init_mystery_event_script(ctx: crate::global::Link<u8>, script: crate::global::Link<u8>) {
    {
        InitScriptContext(
            ctx,
            crate::label!(gMysteryEventScriptCmdTable),
            crate::label!(gMysteryEventScriptCmdTableEnd),
        )
    };
    {
        SetupBytecodeScript(ctx, script.rom())
    };
    {
        data(ctx, SCRIPT_BASE).write(script.ptr() as usize as u32)
    };
    {
        data(ctx, OFFSET).write(0)
    };
    {
        set_status(ctx, MEVENT_STATUS_LOAD_OK)
    };
    {
        data(ctx, VALID).write(0)
    };
}

fn run_command(ctx: crate::global::Link<u8>) -> bool {
    let ran = { RunScriptCommand(ctx) } != 0;
    ran && { data(ctx, VALID).read() } != 0
}

#[unsafe(no_mangle)]
pub fn InitMysteryEventScriptContext(script: crate::global::Link<u8>) {
    {
        init_mystery_event_script(context(), script)
    };
}

#[unsafe(no_mangle)]
pub fn RunMysteryEventScriptContextCommand(mut status: crate::global::Loan<'_, u32>) -> u32 {
    let ctx = context();
    let running = { run_command(ctx) };
    {
        *status = data(ctx, STATUS).read()
    };
    u32::from(running)
}

#[unsafe(no_mangle)]
pub fn RunMysteryEventScript(script: crate::global::Link<u8>) -> u32 {
    let ctx = context();
    {
        init_mystery_event_script(ctx, script)
    };
    while run_command(ctx) {}
    data(ctx, STATUS).read()
}

#[unsafe(no_mangle)]
pub fn SetMysteryEventScriptStatus(status: u32) {
    {
        set_status(context(), status)
    };
}

#[inline]
fn gift() -> crate::global::Link<u8> {
    {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                (gSaveBlock1Ptr.as_ptr().cast_const())
                    .read()
                    .cast::<u8>()
                    .add(SB1_RECORD_MIXING_GIFT),
            )
        }
    }
}

fn gift_checksum() -> i32 {
    let data = { gift().add(GIFT_DATA) };
    (0..GIFT_DATA_SIZE)
        .map(|i| i32::from(data.add(i).read()))
        .sum()
}

fn clear_record_mixing_gift() {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            gift().ptr().write_bytes(0, GIFT_SIZE)
        }
    };
}

#[unsafe(no_mangle)]
pub fn GetRecordMixingGift() -> u16 {
    let g = { gift() };
    let data = { g.add(GIFT_DATA) };
    let checksum = { gift_checksum() };
    let stored = { g.add(GIFT_CHECKSUM).cast::<u32>().read() } as i32;
    let (unk0, quantity, item_id) = {
        (
            data.read(),
            data.add(1).read(),
            data.add(2).cast::<u16>().read(),
        )
    };
    if unk0 == 0 || quantity == 0 || item_id == 0 || checksum == 0 || checksum != stored {
        {
            clear_record_mixing_gift()
        };
        return 0;
    }
    let remaining = quantity - 1;
    {
        data.add(1).write(remaining)
    };
    if remaining == 0 {
        {
            clear_record_mixing_gift()
        };
    } else {
        {
            g.add(GIFT_CHECKSUM)
                .cast::<u32>()
                .write(gift_checksum() as u32)
        };
    }
    item_id
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_end(ctx: crate::global::Link<u8>) -> u8 {
    {
        StopScript(ctx)
    };
    1
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_checkcompat(ctx: crate::global::Link<u8>) -> u8 {
    let offset = { ScriptReadWord(ctx) };
    {
        data(ctx, OFFSET).write(offset)
    };
    let unk0 = { ScriptReadHalfword(ctx) };
    let unk1 = { ScriptReadWord(ctx) };
    let unk2 = { ScriptReadHalfword(ctx) };
    let version = { ScriptReadWord(ctx) };
    if check_compatibility(unk0, unk1, unk2, version) {
        {
            data(ctx, VALID).write(1)
        };
    } else {
        {
            expand(crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::mystery_event_msg::gText_MysteryEventCantBeUsed,
            )))
        };
        {
            set_status(context(), MEVENT_STATUS_FAILURE)
        };
    }
    1
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_nop(_ctx: crate::global::Loan<'_, u8>) -> u8 {
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_setstatus(ctx: crate::global::Link<u8>) -> u8 {
    let status = { read_byte(ctx) };
    {
        set_status(ctx, u32::from(status))
    };
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_setmsg(ctx: crate::global::Link<u8>) -> u8 {
    let status = { read_byte(ctx) };
    let message = { read_pointer(ctx) };
    if status == MEVENT_STATUS_FF || u32::from(status) == { data(ctx, STATUS).read() } {
        {
            expand(message.rom())
        };
    }
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_runscript(ctx: crate::global::Link<u8>) -> u8 {
    let script = { read_pointer(ctx) };
    {
        RunScriptImmediately(script.rom())
    };
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_setenigmaberry(ctx: crate::global::Link<u8>) -> u8 {
    let had_berry = { IsEnigmaBerryValid() } != 0;
    let berry = { read_pointer(ctx) };
    let name = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (gSaveBlock1Ptr.as_ptr().cast_const())
                .read()
                .cast::<u8>()
                .add(SB1_ENIGMA_BERRY_NAME)
        }
    };
    let var1 = (crate::gl!(&raw gStringVar1)).cast::<u8>();
    let var2 = (crate::gl!(&raw gStringVar2)).cast::<u8>();
    {
        StringCopyN(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(var1)
            },
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(name)
            },
            BERRY_NAME_LENGTH + 1,
        )
    };
    {
        SetEnigmaBerry(berry)
    };
    {
        StringCopyN(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(var2)
            },
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(name)
            },
            BERRY_NAME_LENGTH + 1,
        )
    };

    let message = if !had_berry {
        &raw const (*crate::c::view::<u8, _>(
            &crate::data::mystery_event_msg::gText_MysteryEventBerry,
        ))
    } else if {
        StringCompare(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(var1)
            },
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(var2)
            },
        )
    } != 0
    {
        &raw const (*crate::c::view::<u8, _>(
            &crate::data::mystery_event_msg::gText_MysteryEventBerryTransform,
        ))
    } else {
        &raw const (*crate::c::view::<u8, _>(
            &crate::data::mystery_event_msg::gText_MysteryEventBerryObtained,
        ))
    };
    {
        expand(unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(message)
        })
    };
    {
        set_status(ctx, MEVENT_STATUS_SUCCESS)
    };
    if { IsEnigmaBerryValid() } == 1 {
        {
            VarSet(VAR_ENIGMA_BERRY_AVAILABLE, 1)
        };
    } else {
        {
            set_status(ctx, MEVENT_STATUS_LOAD_ERROR)
        };
    }
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_giveribbon(ctx: crate::global::Link<u8>) -> u8 {
    let index = { read_byte(ctx) };
    let ribbon_id = { read_byte(ctx) };
    GiveGiftRibbonToParty(index, ribbon_id);
    {
        expand(crate::global::Rom::of(crate::c::view::<u8, _>(
            &crate::data::mystery_event_msg::gText_MysteryEventSpecialRibbon,
        )))
    };
    {
        set_status(ctx, MEVENT_STATUS_SUCCESS)
    };
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_initramscript(ctx: crate::global::Link<u8>) -> u8 {
    let map_group = { read_byte(ctx) };
    let map_num = { read_byte(ctx) };
    let object_id = { read_byte(ctx) };
    let script = { read_pointer(ctx) };
    let script_end = { read_pointer(ctx) };
    let size = (script_end.ptr() as usize).wrapping_sub(script.ptr() as usize) as u16;
    {
        InitRamScript(script.rom(), size, map_group, map_num, object_id)
    };
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_givenationaldex(ctx: crate::global::Link<u8>) -> u8 {
    {
        EnableNationalPokedex()
    };
    {
        expand(crate::global::Rom::of(crate::c::view::<u8, _>(
            &crate::data::mystery_event_msg::gText_MysteryEventNationalDex,
        )))
    };
    {
        set_status(ctx, MEVENT_STATUS_SUCCESS)
    };
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_addrareword(ctx: crate::global::Link<u8>) -> u8 {
    let word = { read_byte(ctx) };
    {
        UnlockTrendySaying(word)
    };
    {
        expand(crate::global::Rom::of(crate::c::view::<u8, _>(
            &crate::data::mystery_event_msg::gText_MysteryEventRareWord,
        )))
    };
    {
        set_status(ctx, MEVENT_STATUS_SUCCESS)
    };
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_setrecordmixinggift(ctx: crate::global::Link<u8>) -> u8 {
    let unk = { read_byte(ctx) };
    let quantity = { read_byte(ctx) };
    let item_id = { ScriptReadHalfword(ctx) };
    if unk == 0 || quantity == 0 || item_id == 0 {
        {
            clear_record_mixing_gift()
        };
    } else {
        let data = { gift().add(GIFT_DATA) };
        {
            data.write(unk)
        };
        {
            data.add(1).write(quantity)
        };
        {
            data.add(2).cast::<u16>().write(item_id)
        };
        {
            gift()
                .add(GIFT_CHECKSUM)
                .cast::<u32>()
                .write(gift_checksum() as u32)
        };
    }
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_givepokemon(ctx: crate::global::Link<u8>) -> u8 {
    let source = { read_pointer(ctx) };
    let mut pokemon = crate::ffi::Align4([0u8; POKEMON_SIZE]);
    let mut mail = crate::ffi::Align4([0u8; MAIL_SIZE]);
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(source.ptr(), pokemon.0.as_mut_ptr(), POKEMON_SIZE)
        }
    };
    let species = {
        GetMonData2(
            crate::global::Loan::items(&mut pokemon.0),
            MON_DATA_SPECIES_OR_EGG,
        )
    } as u16;
    let name = if species == SPECIES_EGG {
        &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_EggNickname))
    } else {
        &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_Pokemon))
    };
    {
        StringCopyN(
            crate::global::Loan::to(crate::gl!(&gStringVar1)).cast(),
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(name)
            },
            POKEMON_NAME_LENGTH + 1,
        )
    };

    if { gPlayerPartyCount.get() } == PARTY_SIZE {
        {
            expand(crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::mystery_event_msg::gText_MysteryEventFullParty,
            )))
        };
        {
            set_status(ctx, MEVENT_STATUS_FAILURE)
        };
        return 0;
    }

    let last = {
        crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gPlayerParty;))
            .cast::<u8>()
            .cast::<u8>()
            .add((PARTY_SIZE as usize - 1) * POKEMON_SIZE)
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(source.ptr(), last.ptr(), POKEMON_SIZE)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(
                source.add(POKEMON_SIZE).ptr(),
                mail.0.as_mut_ptr(),
                MAIL_SIZE,
            )
        }
    };
    if species != SPECIES_EGG {
        let dex = { SpeciesToNationalPokedexNum(species) };
        {
            GetSetPokedexFlag(dex, FLAG_SET_SEEN)
        };
        {
            GetSetPokedexFlag(dex, FLAG_SET_CAUGHT)
        };
    }
    let held_item = { GetMonData2(last, MON_DATA_HELD_ITEM) } as u16;
    if { ItemIsMail(held_item) } != 0 {
        {
            GiveMailToMon(last, crate::global::Loan::items(&mut mail.0))
        };
    }
    {
        CompactPartySlots()
    };
    {
        CalculatePlayerPartyCount()
    };
    {
        expand(crate::global::Rom::of(crate::c::view::<u8, _>(
            &crate::data::mystery_event_msg::gText_MysteryEventSentOver,
        )))
    };
    {
        set_status(ctx, MEVENT_STATUS_SUCCESS)
    };
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_addtrainer(ctx: crate::global::Link<u8>) -> u8 {
    let source = { read_pointer(ctx) };
    let dest = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (gSaveBlock2Ptr.as_ptr().cast_const())
                .read()
                .cast::<u8>()
                .add(SB2_EREADER_TRAINER)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(source.ptr(), dest, EREADER_TRAINER_SIZE)
        }
    };
    {
        ValidateEReaderTrainer()
    };
    {
        expand(crate::global::Rom::of(crate::c::view::<u8, _>(
            &crate::data::mystery_event_msg::gText_MysteryEventNewTrainer,
        )))
    };
    {
        set_status(ctx, MEVENT_STATUS_SUCCESS)
    };
    0
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_enableresetrtc(ctx: crate::global::Link<u8>) -> u8 {
    {
        EnableResetRTC()
    };
    {
        expand(crate::global::Rom::of(crate::c::view::<u8, _>(
            &crate::data::strings::gText_InGameClockUsable,
        )))
    };
    {
        set_status(ctx, MEVENT_STATUS_SUCCESS)
    };
    0
}

fn read_range(ctx: crate::global::Link<u8>) -> (crate::global::Link<u8>, usize) {
    let start = { read_pointer(ctx) };
    let end = { read_pointer(ctx) };
    (
        start,
        (end.ptr() as usize).wrapping_sub(start.ptr() as usize),
    )
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_checksum(ctx: crate::global::Link<u8>) -> u8 {
    let expected = { ScriptReadWord(ctx) } as i32;
    let (start, length) = { read_range(ctx) };
    if expected != { CalcByteArraySum(start.rom(), length as u32) } as i32 {
        {
            data(ctx, VALID).write(0)
        };
        {
            set_status(ctx, MEVENT_STATUS_LOAD_ERROR)
        };
    }
    1
}

#[unsafe(no_mangle)]
pub fn MEScrCmd_crc(ctx: crate::global::Link<u8>) -> u8 {
    let expected = { ScriptReadWord(ctx) } as i32;
    let (start, length) = { read_range(ctx) };
    if expected != i32::from(CalcCRC16(start.rom(), length as i32)) {
        {
            data(ctx, VALID).write(0)
        };
        {
            set_status(ctx, MEVENT_STATUS_LOAD_ERROR)
        };
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_emerald_scripts_are_compatible() {
        assert!(check_compatibility(1, 1, 4, 1 << 9));
        assert!(!check_compatibility(1, 1, 4, 0x80));
        assert!(!check_compatibility(0, 1, 4, 1 << 9));
    }
}
