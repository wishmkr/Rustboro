//! The game's entry point and frame loop (`AgbMain`, called from crt0.s),
//! interrupt handlers, key reading and soft reset. The interrupt dispatcher
//! itself (`IntrMain`, crt0.rs) is copied to IWRAM here.

use crate::battle_controllers::TryReceiveLinkBattleData;
use crate::battle_main::gBattleTypeFlags;
use crate::bg::ResetBgs;
use crate::dma3_manager::{ClearDma3Requests, ProcessDma3Requests};
use crate::ffi::{Align4, MainCallback};
use crate::gpu_regs::{
    CopyBufferedValuesToGpuRegs, EnableInterrupts, GetGpuReg, InitGpuRegManager, SetGpuReg,
};
use crate::intro::CB2_InitCopyrightScreenAfterBootup;
use crate::librfu_rfu::rfu_REQ_stopMode;
use crate::librfu_rfu::rfu_waitREQComplete;
use crate::link::HandleLinkConnection;
use crate::link::LinkVSync;
use crate::link::gWirelessCommType;
use crate::link_rfu_2::InitRFU;
use crate::link_rfu_2::RfuVSync;
use crate::link_rfu_3::UpdateWirelessStatusIndicatorSprite;
use crate::load_save::{
    CheckForFlashMemory, gFlashMemoryPresent, gPokemonStorage, gPokemonStoragePtr, gSaveBlock2Ptr,
    gSaveblock2,
};
use crate::m4a::m4aSoundInit;
use crate::m4a::m4aSoundMain;
use crate::m4a::m4aSoundVSyncOff;
use crate::m4a_engine::m4aSoundVSync;
use crate::play_time::PlayTimeCounter_Update;
use crate::rtc::RtcInit;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::siirtc::SiiRtcProtect;
use crate::sound::InitMapMusic;
use crate::sound::MapMusicMain;
use crate::sprite::ClearSpriteCopyRequests;
use crate::text::SetDefaultFontsPointer;
use crate::trainer_hill::gTrainerHillVBlankCounter;
use crate::{Random, SeedRng};

/// What IntrMain (crt0.rs) calls: the C ABI.
pub type IntrFunc = unsafe extern "C" fn();

#[cfg(target_arch = "arm")]
const MAIN_SIZE: usize = 0x43c;
const M_CALLBACK1: usize = 0x000;
const M_CALLBACK2: usize = 0x004;
const M_VBLANK_CALLBACK: usize = 0x00c;
const M_HBLANK_CALLBACK: usize = 0x010;
const M_VCOUNT_CALLBACK: usize = 0x014;
const M_SERIAL_CALLBACK: usize = 0x018;
const M_INTR_CHECK: usize = 0x01c;
const M_VBLANK_COUNTER1: usize = 0x020;
const M_VBLANK_COUNTER2: usize = 0x024;
const M_HELD_KEYS_RAW: usize = 0x028;
const M_NEW_KEYS_RAW: usize = 0x02a;
const M_HELD_KEYS: usize = 0x02c;
const M_NEW_KEYS: usize = 0x02e;
const M_NEW_AND_REPEATED_KEYS: usize = 0x030;
const M_KEY_REPEAT_COUNTER: usize = 0x032;
const M_WATCHED_KEYS_PRESSED: usize = 0x034;
const M_WATCHED_KEYS_MASK: usize = 0x036;
const M_STATE: usize = 0x438;
/// `oamLoadDisabled:1`, `inBattle:1`, `anyLinkBattlerHasFrontierPass:1`.
const M_FLAGS: usize = 0x439;
const M_IN_BATTLE: u8 = 0x02;

const INTR_FLAG_VBLANK: u16 = 1 << 0;
const INTR_FLAG_HBLANK: u16 = 1 << 1;
const INTR_FLAG_VCOUNT: u16 = 1 << 2;
const INTR_FLAG_SERIAL: u16 = 1 << 7;
const DISPSTAT_VCOUNT_INTR: u16 = 0x20;
const REG_OFFSET_DISPSTAT: u8 = 0x04;

const A_BUTTON: u16 = 1 << 0;
const B_BUTTON: u16 = 1 << 1;
const SELECT_BUTTON: u16 = 1 << 2;
const START_BUTTON: u16 = 1 << 3;
const L_BUTTON: u16 = 1 << 9;
const B_START_SELECT: u16 = B_BUTTON | START_BUTTON | SELECT_BUTTON;
const KEYS_MASK: u16 = 0x03ff;

const REG_KEYINPUT: crate::global::Link<u16> = crate::global::Link::io(0x0400_0130);
const REG_WAITCNT: crate::global::Link<u16> = crate::global::Link::io(0x0400_0204);
const REG_IME: crate::global::Link<u16> = crate::global::Link::io(0x0400_0208);
const REG_TM1CNT_L: crate::global::Link<u16> = crate::global::Link::io(0x0400_0104);
const REG_TM1CNT_H: crate::global::Link<u16> = crate::global::Link::io(0x0400_0106);
const REG_DMA_CNT_H: [usize; 3] = [0x0400_00c6, 0x0400_00d2, 0x0400_00de];
// SAFETY: the word the BIOS jumps through on an interrupt.
const INTR_VECTOR: crate::global::Link<*mut u32> =
    unsafe { crate::global::Link::new(0x0300_7ffc as *mut *mut u32) };
/// `INTR_CHECK`, the BIOS interrupt-wait flags.
// SAFETY: the halfword the BIOS keeps the interrupts seen in.
const INTR_CHECK: crate::global::Link<u16> =
    unsafe { crate::global::Link::new(0x0300_7ff8 as *mut u16) };
// SAFETY: palette RAM.
const BG_PLTT: crate::global::Link<u16> = crate::global::Link::<u16>::video(0x0500_0000 as usize);
const WAITCNT_SETTING: u16 = 0x4014;
const RGB_WHITE: u16 = 0x7fff;
const OPTIONS_BUTTON_MODE_L_EQUALS_A: u8 = 2;
const SB2_OPTIONS_BUTTON_MODE: usize = 0x13;
const BATTLE_TYPE_LINK_FRONTIER_RECORDED: u32 = 0x0101_3f02;
const MAX_POKEMON_CRIES: usize = 2;
const POKEMON_CRY_SONG_SIZE: usize = 0x34;
const SOUND_INFO_PCM_DMA_COUNTER: usize = 4;
const RESET_ALL: u32 = 0xff;
const INTR_COUNT: usize = 14;

#[unsafe(no_mangle)]
pub static gGameVersion: u8 = 3; // VERSION_EMERALD
#[unsafe(no_mangle)]
pub static gGameLanguage: u8 = 2; // LANGUAGE_ENGLISH
#[unsafe(no_mangle)]
pub static BuildDateTime: crate::ffi::RomBytes<17> = crate::ffi::RomBytes(*b"2005 02 21 11:10\0");

#[unsafe(no_mangle)]
pub static gIntrTableTemplate: [IntrFunc; INTR_COUNT] = [
    vcount_intr,
    serial_intr,
    Timer3Intr,
    hblank_intr,
    vblank_intr,
    intr_dummy,
    intr_dummy,
    intr_dummy,
    intr_dummy,
    intr_dummy,
    intr_dummy,
    intr_dummy,
    intr_dummy,
    intr_dummy,
];

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gKeyRepeatStartDelay: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gLinkTransferringData: crate::global::Global<u8> = crate::global::Global::new(0);
/// `struct Main`, 0x43c bytes.
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMain: crate::global::Global<crate::types::Main> =
    crate::global::Global::new(crate::c::zeroed());

#[cfg(target_arch = "arm")]
const _: () = assert!(core::mem::size_of::<crate::types::Main>() == MAIN_SIZE);

/// `gMain`, typed.
///
/// Relies on:
/// No other reference to it may be in use while the result lives.
pub fn main() -> crate::global::Link<crate::types::Main> {
    crate::global::Loan::to(crate::gl!(&gMain))
}
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gKeyRepeatContinueDelay: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSoftResetDisabled: crate::global::Global<u8> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gIntrTable: crate::global::Global<Align4<[usize; INTR_COUNT]>> =
    crate::global::Global::new(Align4([0; INTR_COUNT]));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gLinkVSyncDisabled: crate::global::Global<u8> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
// IntrMain is 0x15C bytes with its literal pool (the C build reserved
// 0x800); rustcheck.sh checks that it still fits.
pub static IntrMain_Buffer: crate::global::Global<Align4<[u32; 0x80]>> =
    crate::global::Global::new(Align4([0; 0x80]));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gPcmDmaCounter: crate::global::Global<i8> = crate::global::Global::new(0);

static UNUSED_VAR: crate::global::Global<u16> = crate::global::Global::new(0);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static TRAINER_ID: crate::global::Global<u16> = crate::global::Global::new(0);

/// `Overworld_SendKeysToLinkIsRunning` with this module's view of its types.
#[inline]
fn Overworld_SendKeysToLinkIsRunning() -> u8 {
    crate::overworld::Overworld_SendKeysToLinkIsRunning() as u8
}
/// `Overworld_RecvKeysFromLinkIsRunning` with this module's view of its types.
#[inline]
fn Overworld_RecvKeysFromLinkIsRunning() -> u8 {
    crate::overworld::Overworld_RecvKeysFromLinkIsRunning() as u8
}
/// `Timer3Intr` with this module's view of its types.
#[inline]
extern "C" fn Timer3Intr() {
    {
        crate::link::Timer3Intr();
    }
}
/// `SetFlashTimerIntr` with this module's view of its types.
#[inline]
fn SetFlashTimerIntr(a0: u8, a1: crate::global::Loan<'_, usize>) -> u8 {
    {
        (unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::agb_flash::SetFlashTimerIntr(a0, a1.ptr().cast())
        }) as u8
    }
}
/// `SoftReset` with this module's view of its types.
#[inline]
fn SoftReset(a0: u32) {
    {
        crate::syscall::soft_reset(a0);
    }
}

#[inline]
fn main_field(offset: usize) -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&gMain))
        .cast::<u8>()
        .add(offset)
}

#[inline]
fn u16_field(offset: usize) -> crate::global::Link<u16> {
    main_field(offset).cast()
}

#[inline]
fn callback(offset: usize) -> Option<fn()> {
    main_field(offset).cast::<Option<fn()>>().read_volatile()
}

#[inline]
fn set_callback(offset: usize, callback: Option<fn()>) {
    main_field(offset)
        .cast::<Option<fn()>>()
        .write_volatile(callback);
}

#[unsafe(no_mangle)]
pub extern "C" fn AgbMain() -> ! {
    // RegisterRamReset already ran in crt0 for the modern build.
    {
        BG_PLTT.write_volatile(RGB_WHITE)
    };
    {
        InitGpuRegManager()
    };
    {
        REG_WAITCNT.write_volatile(WAITCNT_SETTING)
    };
    {
        InitKeys()
    };
    {
        InitIntrHandlers()
    };
    {
        m4aSoundInit()
    };
    {
        EnableVCountIntrAtLine150()
    };
    {
        InitRFU()
    };
    {
        RtcInit()
    };
    {
        CheckForFlashMemory()
    };
    {
        init_main_callbacks()
    };
    {
        InitMapMusic()
    };
    {
        ClearDma3Requests()
    };
    {
        ResetBgs()
    };
    {
        SetDefaultFontsPointer()
    };
    {
        crate::malloc::InitHeap()
    };
    {
        crate::global::Loan::to(&gSoftResetDisabled).write(0)
    };
    if { gFlashMemoryPresent.get() } != 1 {
        {
            SetMainCallback2(None)
        };
    }
    {
        crate::global::Loan::to(&gLinkTransferringData).write(0)
    };
    {
        crate::global::Loan::to(&UNUSED_VAR).write(0xfc0)
    };

    loop {
        {
            read_keys()
        };
        let held_raw = { u16_field(M_HELD_KEYS_RAW).read() };
        if { gSoftResetDisabled.get() } == 0
            && held_raw & A_BUTTON != 0
            && held_raw & B_START_SELECT == B_START_SELECT
        {
            {
                rfu_REQ_stopMode()
            };
            {
                rfu_waitREQComplete()
            };
            {
                DoSoftReset()
            };
        }

        if { Overworld_SendKeysToLinkIsRunning() } == 1 {
            {
                crate::global::Loan::to(&gLinkTransferringData).write(1)
            };
            {
                update_link_and_call_callbacks()
            };
            {
                crate::global::Loan::to(&gLinkTransferringData).write(0)
            };
        } else {
            {
                crate::global::Loan::to(&gLinkTransferringData).write(0)
            };
            {
                update_link_and_call_callbacks()
            };
            if { Overworld_RecvKeysFromLinkIsRunning() } == 1 {
                {
                    u16_field(M_NEW_KEYS).write(0)
                };
                {
                    ClearSpriteCopyRequests()
                };
                {
                    crate::global::Loan::to(&gLinkTransferringData).write(1)
                };
                {
                    update_link_and_call_callbacks()
                };
                {
                    crate::global::Loan::to(&gLinkTransferringData).write(0)
                };
            }
        }
        {
            PlayTimeCounter_Update()
        };
        {
            MapMusicMain()
        };
        {
            wait_for_vblank()
        };
    }
}

fn update_link_and_call_callbacks() {
    if { HandleLinkConnection() } == 0 {
        {
            call_callbacks()
        };
    }
}

fn init_main_callbacks() {
    {
        main_field(M_VBLANK_COUNTER1).cast::<u32>().write(0)
    };
    {
        crate::global::Loan::to(crate::gl!(&gTrainerHillVBlankCounter))
            .write(crate::global::Link::NULL)
    };
    {
        main_field(M_VBLANK_COUNTER2).cast::<u32>().write(0)
    };
    {
        set_callback(M_CALLBACK1, None)
    };
    {
        SetMainCallback2(Some(CB2_InitCopyrightScreenAfterBootup))
    };
    {
        gSaveBlock2Ptr.point_at(crate::global::Loan::to(crate::gl!(&gSaveblock2)).seen())
    };
    crate::global::Loan::to(crate::gl!(&gPokemonStoragePtr))
        .write(crate::global::Loan::to(crate::gl!(&gPokemonStorage)).cast());
}

fn call_callbacks() {
    if let Some(cb) = { callback(M_CALLBACK1) } {
        {
            cb()
        };
    }
    if let Some(cb) = { callback(M_CALLBACK2) } {
        {
            cb()
        };
    }
}

#[unsafe(no_mangle)]
pub fn SetMainCallback2(callback: Option<MainCallback>) {
    {
        set_callback(M_CALLBACK2, callback)
    };
    {
        main_field(M_STATE).write(0)
    };
}

#[unsafe(no_mangle)]
pub fn StartTimer1() {
    {
        REG_TM1CNT_H.write_volatile(0x80)
    };
}

#[unsafe(no_mangle)]
pub fn SeedRngAndSetTrainerId() {
    let value = { REG_TM1CNT_L.read_volatile() };
    SeedRng(value);
    {
        REG_TM1CNT_H.write_volatile(0)
    };
    {
        crate::global::Loan::to(&TRAINER_ID).write(value)
    };
}

#[unsafe(no_mangle)]
pub fn GetGeneratedTrainerIdLower() -> u16 {
    TRAINER_ID.get()
}

#[unsafe(no_mangle)]
pub fn EnableVCountIntrAtLine150() {
    let value = ({ GetGpuReg(REG_OFFSET_DISPSTAT) } & 0xff) | (150 << 8);
    {
        SetGpuReg(REG_OFFSET_DISPSTAT, value | DISPSTAT_VCOUNT_INTR)
    };
    {
        EnableInterrupts(INTR_FLAG_VCOUNT)
    };
}

#[unsafe(no_mangle)]
pub fn InitKeys() {
    {
        crate::global::Loan::to(&gKeyRepeatContinueDelay).write(5)
    };
    {
        crate::global::Loan::to(&gKeyRepeatStartDelay).write(40)
    };
    for field in [
        M_HELD_KEYS,
        M_NEW_KEYS,
        M_NEW_AND_REPEATED_KEYS,
        M_HELD_KEYS_RAW,
        M_NEW_KEYS_RAW,
    ] {
        {
            u16_field(field).write(0)
        };
    }
}

fn read_keys() {
    let key_input = { REG_KEYINPUT.read_volatile() } ^ KEYS_MASK;
    let held_raw = { u16_field(M_HELD_KEYS_RAW).read() };
    let new_raw = key_input & !held_raw;
    {
        u16_field(M_NEW_KEYS_RAW).write(new_raw)
    };
    {
        u16_field(M_NEW_KEYS).write(new_raw)
    };
    {
        u16_field(M_NEW_AND_REPEATED_KEYS).write(new_raw)
    };

    // Key repeat compares the raw input with the *remapped* held keys, so it
    // doesn't work for L in L=A mode; kept as in the original.
    if key_input != 0 && { u16_field(M_HELD_KEYS).read() } == key_input {
        let counter = { u16_field(M_KEY_REPEAT_COUNTER).read() }.wrapping_sub(1);
        {
            u16_field(M_KEY_REPEAT_COUNTER).write(counter)
        };
        if counter == 0 {
            {
                u16_field(M_NEW_AND_REPEATED_KEYS).write(key_input)
            };
            u16_field(M_KEY_REPEAT_COUNTER).write(gKeyRepeatContinueDelay.get());
        }
    } else {
        u16_field(M_KEY_REPEAT_COUNTER).write(gKeyRepeatStartDelay.get());
    }

    {
        u16_field(M_HELD_KEYS_RAW).write(key_input)
    };
    {
        u16_field(M_HELD_KEYS).write(key_input)
    };

    let sb2 = { gSaveBlock2Ptr.link().cast::<u8>() };
    if {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        sb2.add(SB2_OPTIONS_BUTTON_MODE).read()
    } == OPTIONS_BUTTON_MODE_L_EQUALS_A
    {
        if { u16_field(M_NEW_KEYS).read() } & L_BUTTON != 0 {
            {
                u16_field(M_NEW_KEYS).write(u16_field(M_NEW_KEYS).read() | A_BUTTON)
            };
        }
        if { u16_field(M_HELD_KEYS).read() } & L_BUTTON != 0 {
            {
                u16_field(M_HELD_KEYS).write(u16_field(M_HELD_KEYS).read() | A_BUTTON)
            };
        }
    }

    let watched = { u16_field(M_WATCHED_KEYS_MASK).read() };
    if { u16_field(M_NEW_KEYS).read() } & watched != 0 {
        {
            u16_field(M_WATCHED_KEYS_PRESSED).write(1)
        };
    }
}

#[unsafe(no_mangle)]
pub fn InitIntrHandlers() {
    let table = (crate::gl!(&raw gIntrTable)).cast::<usize>();
    for (i, handler) in gIntrTableTemplate.iter().enumerate() {
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                table.add(i).write(*handler as usize)
            }
        };
    }
    // DmaCopy32(3, IntrMain, IntrMain_Buffer, sizeof(IntrMain_Buffer))
    let buffer = (crate::gl!(&raw IntrMain_Buffer)).cast::<u32>();
    let dma3 = crate::global::Link::<u32>::io(0x0400_00d4);
    {
        dma3.write_volatile(crate::crt0::IntrMain as *const () as usize as u32)
    };
    {
        dma3.add(1).write_volatile(buffer as usize as u32)
    };
    {
        dma3.add(2).write_volatile((0x8400 << 16) | 0x80)
    };
    {
        dma3.add(2).read_volatile()
    };
    {
        INTR_VECTOR.write_volatile(buffer)
    };
    {
        SetVBlankCallback(None)
    };
    {
        SetHBlankCallback(None)
    };
    {
        SetSerialCallback(None)
    };
    {
        REG_IME.write_volatile(1)
    };
    {
        EnableInterrupts(INTR_FLAG_VBLANK)
    };
}

#[unsafe(no_mangle)]
pub fn SetVBlankCallback(callback: Option<fn()>) {
    {
        set_callback(M_VBLANK_CALLBACK, callback)
    };
}

#[unsafe(no_mangle)]
pub fn SetHBlankCallback(callback: Option<fn()>) {
    {
        set_callback(M_HBLANK_CALLBACK, callback)
    };
}

#[unsafe(no_mangle)]
pub fn SetVCountCallback(callback: Option<fn()>) {
    {
        set_callback(M_VCOUNT_CALLBACK, callback)
    };
}

#[unsafe(no_mangle)]
pub fn RestoreSerialTimer3IntrHandlers() {
    let table = (crate::gl!(&raw gIntrTable)).cast::<usize>();
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            table.add(1).write(serial_intr as IntrFunc as usize)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            table.add(2).write(Timer3Intr as IntrFunc as usize)
        }
    };
}

#[unsafe(no_mangle)]
pub fn SetSerialCallback(callback: Option<fn()>) {
    {
        set_callback(M_SERIAL_CALLBACK, callback)
    };
}

#[inline]
fn mark_interrupt(flag: u16) {
    {
        INTR_CHECK.write_volatile(INTR_CHECK.read_volatile() | flag)
    };
    let check = { u16_field(M_INTR_CHECK) };
    {
        check.write_volatile(check.read_volatile() | flag)
    };
}

extern "C" fn vblank_intr() {
    if { gWirelessCommType.read_volatile() } != 0 {
        {
            RfuVSync()
        };
    } else if { gLinkVSyncDisabled.read_volatile() } == 0 {
        {
            LinkVSync()
        };
    }

    let counter1 = main_field(M_VBLANK_COUNTER1).cast::<u32>();
    {
        counter1.write_volatile(counter1.read_volatile().wrapping_add(1))
    };
    let hill = { crate::gl!(&gTrainerHillVBlankCounter).read_volatile() };
    if !hill.is_null() && { hill.read_volatile() } < 0xffff_ffff {
        {
            hill.write_volatile(hill.read_volatile() + 1)
        };
    }
    if let Some(cb) = { callback(M_VBLANK_CALLBACK) } {
        {
            cb()
        };
    }
    let counter2 = main_field(M_VBLANK_COUNTER2).cast::<u32>();
    {
        counter2.write_volatile(counter2.read_volatile().wrapping_add(1))
    };

    {
        CopyBufferedValuesToGpuRegs()
    };
    {
        ProcessDma3Requests()
    };
    let pcm = {
        crate::global::Loan::to(crate::gl!(&@at crate::m4a::gSoundInfo;))
            .cast::<u8>()
            .add(SOUND_INFO_PCM_DMA_COUNTER)
            .read_volatile()
    };
    {
        gPcmDmaCounter.write_volatile(pcm as i8)
    };
    {
        m4aSoundMain()
    };
    {
        TryReceiveLinkBattleData()
    };

    let in_battle = { main_field(M_FLAGS).read_volatile() } & M_IN_BATTLE != 0;
    let flags = { gBattleTypeFlags.read_volatile() };
    if !in_battle || flags & BATTLE_TYPE_LINK_FRONTIER_RECORDED == 0 {
        Random();
    }
    {
        UpdateWirelessStatusIndicatorSprite()
    };
    {
        mark_interrupt(INTR_FLAG_VBLANK)
    };
}

#[unsafe(no_mangle)]
pub fn InitFlashTimer() {
    let table = (crate::gl!(&raw gIntrTable)).cast::<usize>();
    {
        SetFlashTimerIntr(2, unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(table.add(7))
        })
    };
}

extern "C" fn hblank_intr() {
    if let Some(cb) = { callback(M_HBLANK_CALLBACK) } {
        {
            cb()
        };
    }
    {
        mark_interrupt(INTR_FLAG_HBLANK)
    };
}

extern "C" fn vcount_intr() {
    if let Some(cb) = { callback(M_VCOUNT_CALLBACK) } {
        {
            cb()
        };
    }
    {
        m4aSoundVSync()
    };
    {
        mark_interrupt(INTR_FLAG_VCOUNT)
    };
}

extern "C" fn serial_intr() {
    if let Some(cb) = { callback(M_SERIAL_CALLBACK) } {
        {
            cb()
        };
    }
    {
        mark_interrupt(INTR_FLAG_SERIAL)
    };
}

extern "C" fn intr_dummy() {}

fn wait_for_vblank() {
    let check = { u16_field(M_INTR_CHECK) };
    {
        check.write_volatile(check.read_volatile() & !INTR_FLAG_VBLANK)
    };
    while { check.read_volatile() } & INTR_FLAG_VBLANK == 0 {}
}

#[unsafe(no_mangle)]
pub fn SetTrainerHillVBlankCounter(counter: crate::global::Link<u32>) {
    crate::global::Loan::to(crate::gl!(&gTrainerHillVBlankCounter)).write(counter);
}

#[unsafe(no_mangle)]
pub fn ClearTrainerHillVBlankCounter() {
    {
        crate::global::Loan::to(crate::gl!(&gTrainerHillVBlankCounter))
            .write(crate::global::Link::NULL)
    };
}

/// `DmaStop(n)`
fn dma_stop(control: usize) {
    let control = control as *mut u16;
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            control.write_volatile(control.read_volatile() & !(0x3000 | 0x0800 | 0x0200))
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            control.write_volatile(control.read_volatile() & !0x8000)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            control.read_volatile()
        }
    };
}

#[unsafe(no_mangle)]
pub fn DoSoftReset() -> ! {
    {
        REG_IME.write_volatile(0)
    };
    {
        m4aSoundVSyncOff()
    };
    {
        ScanlineEffect_Stop()
    };
    for control in REG_DMA_CNT_H {
        {
            dma_stop(control)
        };
    }
    {
        SiiRtcProtect()
    };
    {
        SoftReset(RESET_ALL)
    };
    #[allow(clippy::empty_loop)]
    loop {}
}

#[unsafe(no_mangle)]
pub fn ClearPokemonCrySongs() {
    let bytes = MAX_POKEMON_CRIES * POKEMON_CRY_SONG_SIZE;
    crate::global::Loan::to(crate::gl!(&@at crate::m4a::gPokemonCrySongs;))
        .cast::<u8>()
        .write_bytes(0, bytes);
}
