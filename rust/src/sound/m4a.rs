//! Translated from `src/m4a.c` by tools/rustport/c2rs.py.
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
    clippy::if_same_then_else,
    clippy::manual_clamp,
    clippy::missing_transmute_annotations,
    dead_code,
    unreachable_code,
    unused_assignments,
    unused_variables
)]

#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::m4a_engine::umul3232H32;
use crate::m4a_mixer::SoundMain;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `MPlayJumpTableCopy` with this module's view of its types.
#[inline]
unsafe fn MPlayJumpTableCopy(a0: *mut Option<fn()>) {
    unsafe {
        crate::m4a_engine::MPlayJumpTableCopy(crate::global::Link::new(a0.cast()));
    }
}

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSoundInfo: crate::global::Global<SoundInfo> = crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gPokemonCrySongs: crate::global::Global<CArray<PokemonCrySong, 2>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gPokemonCryMusicPlayers: crate::global::Global<CArray<MusicPlayerInfo, 2>> =
    crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMPlayInfo_BGM: crate::global::Global<MusicPlayerInfo> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMPlayJumpTable: crate::global::Global<CArray<Option<fn()>, 36>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gCgbChans: crate::global::Global<CArray<CgbChannel, 4>> =
    crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMPlayInfo_SE1: crate::global::Global<MusicPlayerInfo> =
    crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMPlayInfo_SE2: crate::global::Global<MusicPlayerInfo> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gPokemonCryTracks: crate::global::Global<CArray<MusicPlayerTrack, 4>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gPokemonCrySong: crate::global::Global<PokemonCrySong> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMPlayMemAccArea: crate::global::Global<Aligned<CArray<u8, 16>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMPlayInfo_SE3: crate::global::Global<MusicPlayerInfo> =
    crate::global::Global::new(zeroed());

/// The music players the sound code runs (the linker script's
/// `gNumMusicPlayers`).
const NUM_MUSIC_PLAYERS: i32 = 4;
/// `gMaxLines` (unused by Emerald's songs).
const MAX_LINES: u8 = 0;

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `MPlayMain` with this module's view of its types.
#[inline]
fn MPlayMain(a0: crate::global::Ref<MusicPlayerInfo>) {
    {
        crate::m4a_engine::MPlayMain(crate::global::Loan::to(a0).cast());
    }
}
/// `TrackStop` with this module's view of its types.
#[inline]
fn TrackStop(a0: crate::global::Ref<MusicPlayerInfo>, a1: crate::global::Ref<MusicPlayerTrack>) {
    {
        crate::m4a_engine::TrackStop(
            crate::global::Loan::to(a0).cast(),
            crate::global::Loan::to(a1).cast(),
        );
    }
}
/// `ply_endtie` with this module's view of its types.
#[inline]
fn ply_endtie(a0: crate::global::Ref<MusicPlayerInfo>, a1: crate::global::Ref<MusicPlayerTrack>) {
    {
        crate::m4a_engine::ply_endtie(
            crate::global::Loan::to(a0).cast(),
            crate::global::Loan::to(a1).cast(),
        );
    }
}
/// `ply_lfos` with this module's view of its types.
#[inline]
fn ply_lfos(a0: crate::global::Ref<MusicPlayerInfo>, a1: crate::global::Ref<MusicPlayerTrack>) {
    {
        crate::m4a_engine::ply_lfos(
            crate::global::Loan::to(a0).cast(),
            crate::global::Loan::to(a1).cast(),
        );
    }
}
/// `ply_mod` with this module's view of its types.
#[inline]
fn ply_mod(a0: crate::global::Ref<MusicPlayerInfo>, a1: crate::global::Ref<MusicPlayerTrack>) {
    {
        crate::m4a_engine::ply_mod(
            crate::global::Loan::to(a0).cast(),
            crate::global::Loan::to(a1).cast(),
        );
    }
}
/// `ply_note` with this module's view of its types.
#[inline]
fn ply_note(
    a0: u32,
    a1: crate::global::Ref<MusicPlayerInfo>,
    a2: crate::global::Ref<MusicPlayerTrack>,
) {
    {
        crate::m4a_engine::ply_note(
            a0,
            crate::global::Loan::to(a1).cast(),
            crate::global::Loan::to(a2).cast(),
        );
    }
}

pub fn MidiKeyToFreq(wav: &crate::global::Global<WaveData>, mut key: u8, fineAdjust: u8) -> u32 {
    let mut fineAdjustShifted: u32 = (fineAdjust as u32) << 24;
    if key > 178 {
        key = 178;
        fineAdjustShifted = 0xff000000;
    }
    let mut val1: u32 =
        (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::m4a_tables::gScaleTable))[key] as u32;
    val1 = shr_u32(
        (*crate::c::view::<CArray<u32, 0>, _>(&crate::data::m4a_tables::gFreqTable))[val1 & 0xF],
        val1 >> 4,
    );
    let mut val2: u32 = (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::m4a_tables::gScaleTable))
        [key as i32 + 1] as u32;
    val2 = shr_u32(
        (*crate::c::view::<CArray<u32, 0>, _>(&crate::data::m4a_tables::gFreqTable))[val2 & 0xF],
        val2 >> 4,
    );
    umul3232H32(
        crate::gl!(wav.freq),
        val1 + umul3232H32(val2 - val1, fineAdjustShifted),
    )
}
fn UnusedDummyFunc() {}
pub fn MPlayContinue(mplayInfo: &crate::global::Global<MusicPlayerInfo>) {
    if crate::gl!(mplayInfo.ident) == ID_NUMBER {
        crate::gl!(mplayInfo.ident += 1);
        crate::gl!(mplayInfo.status &= 0x7fffffff);
        crate::gl!(mplayInfo.ident = ID_NUMBER);
    }
}
pub fn MPlayFadeOut(mplayInfo: &crate::global::Global<MusicPlayerInfo>, speed: u16) {
    if crate::gl!(mplayInfo.ident) == ID_NUMBER {
        crate::gl!(mplayInfo.ident += 1);
        crate::gl!(mplayInfo.fadeOC = speed);
        crate::gl!(mplayInfo.fadeOI = speed);
        crate::gl!(mplayInfo.fadeOV = 256);
        crate::gl!(mplayInfo.ident = ID_NUMBER);
    }
}
// hand-written: tools/rustport/overrides/m4a/m4aSoundInit.rs
// c2rs-uses: SoundInit MPlayExtender m4aSoundMode MPlayOpen gSoundInfo gCgbChans gNumMusicPlayers gMPlayTable gMPlayMemAccArea gPokemonCrySong gPokemonCrySongTemplate gPokemonCryMusicPlayers gPokemonCryTracks
#[unsafe(no_mangle)]
pub fn m4aSoundInit() {
    // The mixer (m4a_mixer.rs) is linked into IWRAM and copied there by
    // Init: no SoundMainRAM_Buffer to copy it into.
    SoundInit(crate::global::Loan::to(crate::gl!(&gSoundInfo)).cast());
    MPlayExtender(crate::global::Loan::to(crate::gl!(&gCgbChans[0])).cast());
    m4aSoundMode(0x94c500);
    let mut i: i32 = 0;
    while i < NUM_MUSIC_PLAYERS {
        let mplayInfo: &crate::global::Global<MusicPlayerInfo> =
            ((*crate::label!(gMPlayTable).cast::<CArray<MusicPlayer, 0>>())[i].info).r();
        MPlayOpen(
            crate::global::Loan::to(mplayInfo),
            ((*crate::label!(gMPlayTable).cast::<CArray<MusicPlayer, 0>>())[i].track).cast(),
            (*crate::label!(gMPlayTable).cast::<CArray<MusicPlayer, 0>>())[i].numTracks,
        );
        crate::gl!(
            mplayInfo.unk_B =
                (*crate::label!(gMPlayTable).cast::<CArray<MusicPlayer, 0>>())[i].unk_A as u8
        );
        crate::gl!(
            mplayInfo.memAccArea = crate::global::Loan::to(crate::gl!(&gMPlayMemAccArea[0]))
        );
        i += 1;
    }
    memcpy(
        crate::global::Loan::to(crate::gl!(&gPokemonCrySong)).cast(),
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    (&raw const (*crate::c::view::<PokemonCrySong, _>(
                        &crate::data::m4a_tables::gPokemonCrySongTemplate,
                    )))
                        .cast_mut() as *mut u8,
                )
            }
        },
        52,
    );
    for i in 0..2i32 {
        let mplayInfo: &crate::global::Global<MusicPlayerInfo> =
            crate::gl!(&gPokemonCryMusicPlayers[i]);
        let track: &crate::global::Global<MusicPlayerTrack> = {
            let gl_i0 = i * 2;
            crate::gl!(&gPokemonCryTracks[gl_i0])
        };
        MPlayOpen(
            crate::global::Loan::to(mplayInfo),
            crate::global::Loan::to(track),
            2,
        );
        crate::gl!(track.chan = crate::global::Link::NULL);
    }
}

#[unsafe(no_mangle)]
pub fn m4aSoundMain() {
    SoundMain();
}
pub fn m4aSongNumStart(n: u16) {
    let mplayTable: crate::global::Loan<'_, MusicPlayer> =
        { crate::label!(gMPlayTable).cast::<MusicPlayer>().link() };
    let songTable: crate::global::Loan<'_, Song> =
        { crate::label!(gSongTable).cast::<Song>().link() };
    let song: &crate::global::Global<Song> = songTable.at(n).r();
    let mplay: &crate::global::Global<MusicPlayer> = mplayTable.at(crate::gl!(song.ms)).r();
    MPlayStart(crate::gl!(mplay.info).r(), crate::gl!(song.header).cast());
}
pub fn m4aSongNumStartOrChange(n: u16) {
    let mplayTable: crate::global::Loan<'_, MusicPlayer> =
        { crate::label!(gMPlayTable).cast::<MusicPlayer>().link() };
    let songTable: crate::global::Loan<'_, Song> =
        { crate::label!(gSongTable).cast::<Song>().link() };
    let song: &crate::global::Global<Song> = songTable.at(n).r();
    let mplay: &crate::global::Global<MusicPlayer> = mplayTable.at(crate::gl!(song.ms)).r();
    if crate::gl!((crate::gl!(mplay.info).r()).songHeader) != crate::gl!(song.header) {
        MPlayStart(crate::gl!(mplay.info).r(), crate::gl!(song.header).cast());
    } else {
        if crate::gl!((crate::gl!(mplay.info).r()).status) & MUSICPLAYER_STATUS_TRACK == 0
            || crate::gl!((crate::gl!(mplay.info).r()).status) & MUSICPLAYER_STATUS_PAUSE != 0
        {
            MPlayStart(crate::gl!(mplay.info).r(), crate::gl!(song.header).cast());
        }
    }
}
fn m4aSongNumStartOrContinue(n: u16) {
    let mplayTable: crate::global::Loan<'_, MusicPlayer> =
        { crate::label!(gMPlayTable).cast::<MusicPlayer>().link() };
    let songTable: crate::global::Loan<'_, Song> =
        { crate::label!(gSongTable).cast::<Song>().link() };
    let song: &crate::global::Global<Song> = songTable.at(n).r();
    let mplay: &crate::global::Global<MusicPlayer> = mplayTable.at(crate::gl!(song.ms)).r();
    if crate::gl!((crate::gl!(mplay.info).r()).songHeader) != crate::gl!(song.header) {
        MPlayStart(crate::gl!(mplay.info).r(), crate::gl!(song.header).cast());
    } else if crate::gl!((crate::gl!(mplay.info).r()).status) & MUSICPLAYER_STATUS_TRACK == 0 {
        MPlayStart(crate::gl!(mplay.info).r(), crate::gl!(song.header).cast());
    } else if crate::gl!((crate::gl!(mplay.info).r()).status) & MUSICPLAYER_STATUS_PAUSE != 0 {
        MPlayContinue(crate::gl!(mplay.info).r());
    }
}
pub fn m4aSongNumStop(n: u16) {
    let mplayTable: crate::global::Loan<'_, MusicPlayer> =
        { crate::label!(gMPlayTable).cast::<MusicPlayer>().link() };
    let songTable: crate::global::Loan<'_, Song> =
        { crate::label!(gSongTable).cast::<Song>().link() };
    let song: &crate::global::Global<Song> = songTable.at(n).r();
    let mplay: &crate::global::Global<MusicPlayer> = mplayTable.at(crate::gl!(song.ms)).r();
    if crate::gl!((crate::gl!(mplay.info).r()).songHeader) == crate::gl!(song.header) {
        m4aMPlayStop(crate::gl!(mplay.info).r());
    }
}
fn m4aSongNumContinue(n: u16) {
    let mplayTable: crate::global::Loan<'_, MusicPlayer> =
        { crate::label!(gMPlayTable).cast::<MusicPlayer>().link() };
    let songTable: crate::global::Loan<'_, Song> =
        { crate::label!(gSongTable).cast::<Song>().link() };
    let song: &crate::global::Global<Song> = songTable.at(n).r();
    let mplay: &crate::global::Global<MusicPlayer> = mplayTable.at(crate::gl!(song.ms)).r();
    if crate::gl!((crate::gl!(mplay.info).r()).songHeader) == crate::gl!(song.header) {
        MPlayContinue(crate::gl!(mplay.info).r());
    }
}
pub fn m4aMPlayAllStop() {
    let mut i: i32 = 0;
    while i < NUM_MUSIC_PLAYERS {
        m4aMPlayStop(((*crate::label!(gMPlayTable).cast::<CArray<MusicPlayer, 0>>())[i].info).r());
        i += 1;
    }
    for i in 0..MAX_POKEMON_CRIES {
        m4aMPlayStop(crate::gl!(&gPokemonCryMusicPlayers[i]));
    }
}
#[unsafe(no_mangle)]
pub fn m4aMPlayContinue(mplayInfo: &crate::global::Global<MusicPlayerInfo>) {
    MPlayContinue(mplayInfo);
}
pub fn m4aMPlayAllContinue() {
    let mut i: i32 = 0;
    while i < NUM_MUSIC_PLAYERS {
        MPlayContinue(((*crate::label!(gMPlayTable).cast::<CArray<MusicPlayer, 0>>())[i].info).r());
        i += 1;
    }
    for i in 0..MAX_POKEMON_CRIES {
        MPlayContinue(crate::gl!(&gPokemonCryMusicPlayers[i]));
    }
}
pub fn m4aMPlayFadeOut(mplayInfo: &crate::global::Global<MusicPlayerInfo>, speed: u16) {
    MPlayFadeOut(mplayInfo, speed);
}
pub fn m4aMPlayFadeOutTemporarily(mplayInfo: &crate::global::Global<MusicPlayerInfo>, speed: u16) {
    if crate::gl!(mplayInfo.ident) == ID_NUMBER {
        crate::gl!(mplayInfo.ident += 1);
        crate::gl!(mplayInfo.fadeOC = speed);
        crate::gl!(mplayInfo.fadeOI = speed);
        crate::gl!(mplayInfo.fadeOV = 257);
        crate::gl!(mplayInfo.ident = ID_NUMBER);
    }
}
pub fn m4aMPlayFadeIn(mplayInfo: &crate::global::Global<MusicPlayerInfo>, speed: u16) {
    if crate::gl!(mplayInfo.ident) == ID_NUMBER {
        crate::gl!(mplayInfo.ident += 1);
        crate::gl!(mplayInfo.fadeOC = speed);
        crate::gl!(mplayInfo.fadeOI = speed);
        crate::gl!(mplayInfo.fadeOV = 2);
        crate::gl!(mplayInfo.status &= 0x7fffffff);
        crate::gl!(mplayInfo.ident = ID_NUMBER);
    }
}
pub fn m4aMPlayImmInit(mplayInfo: &crate::global::Global<MusicPlayerInfo>) {
    let mut trackCount: i32 = crate::gl!(mplayInfo.trackCount) as i32;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::gl!(mplayInfo.tracks).cast();
    while trackCount > 0 {
        if (*track).flags as i32 & MPT_FLG_EXIST != 0 && (*track).flags as i32 & MPT_FLG_START != 0
        {
            Clear64byte(track.cast());
            (*track).flags = MPT_FLG_EXIST as u8;
            (*track).bendRange = 2;
            (*track).volX = 64;
            (*track).lfoSpeed = 22;
            (*track).tone.r#type = 1;
        }
        trackCount -= 1;
        track = track.at(1);
    }
}
pub fn MPlayExtender(mut cgbChans: crate::global::Link<CgbChannel>) {
    let mut ident: u32 = 0;
    crate::global::Link::<u16>::io(67108996_).write_volatile(143);
    crate::global::Link::<u16>::io(67108992_).write_volatile(0);
    crate::global::Link::<u8>::io(67108963_).write_volatile(0x8);
    crate::global::Link::<u8>::io(67108969_).write_volatile(0x8);
    crate::global::Link::<u8>::io(67108985_).write_volatile(0x8);
    crate::global::Link::<u8>::io(67108965_).write_volatile(0x80);
    crate::global::Link::<u8>::io(67108973_).write_volatile(0x80);
    crate::global::Link::<u8>::io(67108989_).write_volatile(0x80);
    crate::global::Link::<u8>::io(67108976_).write_volatile(0);
    crate::global::Link::<u8>::io(67108992_).write_volatile(0x77);
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    ident = crate::gl!(soundInfo.ident);
    if ident != ID_NUMBER {
        return;
    }
    crate::gl!(soundInfo.ident += 1);
    crate::gl!(
        gMPlayJumpTable[8] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                Option<
                    fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
                >,
                Option<fn()>,
            >(Some(ply_memacc))
        }
    );
    crate::gl!(
        gMPlayJumpTable[17] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                Option<
                    fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
                >,
                Option<fn()>,
            >(Some(ply_lfos))
        }
    );
    crate::gl!(
        gMPlayJumpTable[19] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                Option<
                    fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
                >,
                Option<fn()>,
            >(Some(ply_mod))
        }
    );
    crate::gl!(
        gMPlayJumpTable[28] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                Option<
                    fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
                >,
                Option<fn()>,
            >(Some(ply_xcmd))
        }
    );
    crate::gl!(
        gMPlayJumpTable[29] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                Option<
                    fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
                >,
                Option<fn()>,
            >(Some(ply_endtie))
        }
    );
    crate::gl!(
        gMPlayJumpTable[30] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<Option<fn(u32)>, Option<fn()>>(Some(SampleFreqSet))
        }
    );
    crate::gl!(
        gMPlayJumpTable[31] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                Option<
                    fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
                >,
                Option<fn()>,
            >(Some(TrackStop))
        }
    );
    crate::gl!(
        gMPlayJumpTable[32] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<Option<fn(crate::global::Ref<MusicPlayerInfo>)>, Option<fn()>>(
                Some(FadeOutBody),
            )
        }
    );
    crate::gl!(
        gMPlayJumpTable[33] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                Option<
                    fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
                >,
                Option<fn()>,
            >(Some(TrkVolPitSet))
        }
    );
    crate::gl!(soundInfo.cgbChans = cgbChans);
    crate::gl!(soundInfo.CgbSound = Some(CgbSound));
    crate::gl!(soundInfo.CgbOscOff = Some(CgbOscOff));
    crate::gl!(soundInfo.MidiKeyToCgbFreq = Some(MidiKeyToCgbFreq));
    crate::gl!(soundInfo.maxLines = MAX_LINES);
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                cgbChans.cast(),
                0x5000040,
            );
        }
    }
    (*cgbChans).r#type = 1;
    (*cgbChans).panMask = 0x11;
    (*cgbChans.at(1)).r#type = 2;
    (*cgbChans.at(1)).panMask = 0x22;
    (*cgbChans.at(2)).r#type = 3;
    (*cgbChans.at(2)).panMask = 0x44;
    (*cgbChans.at(3)).r#type = 4;
    (*cgbChans.at(3)).panMask = 0x88;
    crate::gl!(soundInfo.ident = ident);
}
// hand-written: tools/rustport/overrides/m4a/MusicPlayerJumpTableCopy.rs
/// `MusicPlayerJumpTableCopy`: the BIOS call `swi 0x2A` (unused by the game).
fn MusicPlayerJumpTableCopy() {
    #[cfg(target_arch = "arm")]
    unsafe {
        core::arch::asm!("swi 0x2A", out("r0") _, out("r1") _, out("r2") _, out("r3") _, out("r12") _, out("lr") _)
    };
}

pub fn ClearChain(x: crate::global::Loan<'_, u8>) {
    let func: Option<fn()> = crate::gl!(gMPlayJumpTable[34]);
    (unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<_, fn(*mut c_void)>(func.unwrap_or_else(|| crate::c::missing()))
    })(x.ptr().cast());
}
pub fn Clear64byte(x: crate::global::Loan<'_, u8>) {
    let func: Option<fn()> = crate::gl!(gMPlayJumpTable[35]);
    (unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<_, fn(*mut c_void)>(func.unwrap_or_else(|| crate::c::missing()))
    })(x.ptr().cast());
}
pub fn SoundInit(mut soundInfo: crate::global::Loan<'_, SoundInfo>) {
    (*soundInfo).ident = 0;
    if crate::global::Link::<u32>::io(67109060_).read_volatile() & 0x2000000 != 0 {
        crate::global::Link::<u32>::io(67109060_).write_volatile(0x84400004);
    }
    if crate::global::Link::<u32>::io(67109072_).read_volatile() & 0x2000000 != 0 {
        crate::global::Link::<u32>::io(67109072_).write_volatile(0x84400004);
    }
    crate::global::Link::<u16>::io(67109062_).write_volatile(DMA_32BIT);
    crate::global::Link::<u16>::io(67109074_).write_volatile(DMA_32BIT);
    crate::global::Link::<u16>::io(67108996_).write_volatile(143);
    crate::global::Link::<u16>::io(67108994_).write_volatile(43278);
    crate::global::Link::<u8>::io(67109001_)
        .write_volatile(crate::global::Link::<u8>::io(67109001_).read_volatile() & 0x3F | 0x40);
    crate::global::Link::<u32>::io(67109052_)
        .write_volatile((*soundInfo).pcmBuffer.as_mut_ptr() as usize as i32 as u32);
    crate::global::Link::<u32>::io(67109056_)
        .write_volatile(67109024_usize as *mut u32 as usize as i32 as u32);
    crate::global::Link::<u32>::io(67109064_).write_volatile(
        (*soundInfo).pcmBuffer.as_mut_ptr() as usize as i32 as u32 + PCM_DMA_BUF_SIZE,
    );
    crate::global::Link::<u32>::io(67109068_)
        .write_volatile(67109028_usize as *mut u32 as usize as i32 as u32);
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        *(0x3007FF0_usize as *mut *mut SoundInfo) = soundInfo.ptr()
    };
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                soundInfo.cast(),
                0x50003ec,
            );
        }
    }
    (*soundInfo).maxChans = 8;
    (*soundInfo).masterVolume = 15;
    (*soundInfo).plynote = Some(ply_note);
    (*soundInfo).CgbSound = Some(DummyFunc);
    (*soundInfo).CgbOscOff = unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<Option<fn()>, Option<fn(u8)>>(Some(DummyFunc))
    };
    (*soundInfo).MidiKeyToCgbFreq = unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<Option<fn()>, Option<fn(u8, u8, u8) -> u32>>(Some(DummyFunc))
    };
    (*soundInfo).ExtVolPit = Some(DummyFunc);
    unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        MPlayJumpTableCopy(crate::gl!(&raw gMPlayJumpTable[0]))
    };
    (*soundInfo).MPlayJumpTable = crate::gl!(&raw gMPlayJumpTable[0]);
    SampleFreqSet(SOUND_MODE_FREQ_13379);
    (*soundInfo).ident = ID_NUMBER;
}
pub fn SampleFreqSet(mut freq: u32) {
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    freq = (freq & 0xF0000) >> 16;
    crate::gl!(soundInfo.freq = freq as u8);
    crate::gl!(
        soundInfo.pcmSamplesPerVBlank = (*crate::c::view::<CArray<u16, 0>, _>(
            &crate::data::m4a_tables::gPcmSamplesPerVBlankTable
        ))[freq - 1] as i32
    );
    crate::gl!(
        soundInfo.pcmDmaPeriod = div_i32(
            PCM_DMA_BUF_SIZE as i32,
            crate::gl!(soundInfo.pcmSamplesPerVBlank)
        ) as u8
    );
    crate::gl!(
        soundInfo.pcmFreq = (597275 * crate::gl!(soundInfo.pcmSamplesPerVBlank) + 5000) / 10000
    );
    crate::gl!(soundInfo.divFreq = (div_i32(0x1000000, crate::gl!(soundInfo.pcmFreq)) + 1) >> 1);
    crate::global::Link::<u16>::io(67109122_).write_volatile(0);
    crate::global::Link::<u16>::io(0x4000100_).write_volatile(
        (div_i32(280896, crate::gl!(soundInfo.pcmSamplesPerVBlank)) as u16).wrapping_neg(),
    );
    m4aSoundVSyncOn();
    while unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        (REG_ADDR_VCOUNT as usize as *mut u8).read_volatile()
    } == 159
    {}
    while unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        (REG_ADDR_VCOUNT as usize as *mut u8).read_volatile()
    } != 159
    {}
    crate::global::Link::<u16>::io(67109122_).write_volatile(TIMER_ENABLE);
}
pub fn m4aSoundMode(mode: u32) {
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    if crate::gl!(soundInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(soundInfo.ident += 1);
    let mut temp: u32 = mode & 255;
    if temp != 0 {
        crate::gl!(soundInfo.reverb = temp as u8 & SOUND_MODE_REVERB_VAL);
    }
    temp = mode & SOUND_MODE_MAXCHN;
    if temp != 0 {
        crate::gl!(soundInfo.maxChans = (temp >> 8) as u8);
        temp = MAX_DIRECTSOUND_CHANNELS;
        let mut chan: crate::global::Loan<'_, SoundChannel> =
            crate::global::Loan::to(crate::gl!(&soundInfo.chans[0])).cast();
        while temp != 0 {
            (*chan).statusFlags = 0;
            temp -= 1;
            chan = chan.at(1);
        }
    }
    temp = mode & SOUND_MODE_MASVOL;
    if temp != 0 {
        crate::gl!(soundInfo.masterVolume = (temp >> 12) as u8);
    }
    temp = mode & SOUND_MODE_DA_BIT;
    if temp != 0 {
        temp = (temp & 0x300000) >> 14;
        crate::global::Link::<u8>::io(67109001_).write_volatile(
            crate::global::Link::<u8>::io(67109001_).read_volatile() & 0x3F | temp as u8,
        );
    }
    temp = mode & SOUND_MODE_FREQ;
    if temp != 0 {
        m4aSoundVSyncOff();
        SampleFreqSet(temp);
    }
    crate::gl!(soundInfo.ident = ID_NUMBER);
}
pub fn SoundClear() {
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    if crate::gl!(soundInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(soundInfo.ident += 1);
    let mut i: i32 = MAX_DIRECTSOUND_CHANNELS as i32;
    let mut chan: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&soundInfo.chans[0])).cast();
    while i > 0 {
        (*chan.cast::<SoundChannel>()).statusFlags = 0;
        i -= 1;
        chan = {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    ((chan.addr() as i32 as u32 + 64) as usize as *mut c_void).cast(),
                )
            }
        };
    }
    chan = crate::gl!(soundInfo.cgbChans).cast();
    if !chan.is_null() {
        i = 1;
        while i <= 4 {
            crate::gl!(soundInfo.CgbOscOff).unwrap_or_else(|| crate::c::missing())(i as u8);
            (*chan.cast::<CgbChannel>()).statusFlags = 0;
            i += 1;
            chan = {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((chan.addr() as i32 as u32 + 64) as usize as *mut c_void).cast(),
                    )
                }
            };
        }
    }
    crate::gl!(soundInfo.ident = ID_NUMBER);
}
#[unsafe(no_mangle)]
pub fn m4aSoundVSyncOff() {
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    if crate::gl!(soundInfo.ident) >= ID_NUMBER && crate::gl!(soundInfo.ident) <= 0x68736d54 {
        crate::gl!(soundInfo.ident += 10);
        if crate::global::Link::<u32>::io(67109060_).read_volatile() & 0x2000000 != 0 {
            crate::global::Link::<u32>::io(67109060_).write_volatile(0x84400004);
        }
        if crate::global::Link::<u32>::io(67109072_).read_volatile() & 0x2000000 != 0 {
            crate::global::Link::<u32>::io(67109072_).write_volatile(0x84400004);
        }
        crate::global::Link::<u16>::io(67109062_).write_volatile(DMA_32BIT);
        crate::global::Link::<u16>::io(67109074_).write_volatile(DMA_32BIT);
        {
            {
                let mut tmp: u32 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Loan::to(crate::gl!(&soundInfo.pcmBuffer[0])).cast(),
                    0x5000318,
                );
            }
        }
    }
}
pub fn m4aSoundVSyncOn() {
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    let ident: u32 = crate::gl!(soundInfo.ident);
    if ident == ID_NUMBER {
        return;
    }
    crate::global::Link::<u16>::io(67109062_).write_volatile(46592);
    crate::global::Link::<u16>::io(67109074_).write_volatile(46592);
    crate::gl!(&soundInfo.pcmDmaCounter).write_volatile(0);
    crate::gl!(soundInfo.ident = ident - 10);
}
pub fn MPlayOpen(
    mut mplayInfo: crate::global::Link<MusicPlayerInfo>,
    mut tracks: crate::global::Link<MusicPlayerTrack>,
    mut trackCount: u8,
) {
    if trackCount == 0 {
        return;
    }
    if trackCount > MAX_MUSICPLAYER_TRACKS {
        trackCount = MAX_MUSICPLAYER_TRACKS;
    }
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    if crate::gl!(soundInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(soundInfo.ident += 1);
    Clear64byte(mplayInfo.cast());
    (*mplayInfo).tracks = tracks;
    (*mplayInfo).trackCount = trackCount;
    (*mplayInfo).status = MUSICPLAYER_STATUS_PAUSE;
    while trackCount != 0 {
        (*tracks).flags = 0;
        trackCount -= 1;
        tracks = tracks.at(1);
    }
    if crate::gl!(soundInfo.MPlayMainHead).is_some() {
        (*mplayInfo).MPlayMainNext = crate::gl!(soundInfo.MPlayMainHead);
        (*mplayInfo).musicPlayerNext = crate::gl!(soundInfo.musicPlayerHead);
        crate::gl!(soundInfo.MPlayMainHead = None);
    }
    crate::gl!(soundInfo.musicPlayerHead = mplayInfo);
    crate::gl!(soundInfo.MPlayMainHead = Some(MPlayMain));
    crate::gl!(soundInfo.ident = ID_NUMBER);
    (*mplayInfo).ident = ID_NUMBER;
}
pub fn MPlayStart(
    mplayInfo: crate::global::Ref<MusicPlayerInfo>,
    songHeader: crate::global::Link<SongHeader>,
) {
    let mut i: i32 = 0;
    let mut unk_B: u8 = 0;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::global::Link::NULL;
    if crate::gl!(mplayInfo.ident) != ID_NUMBER {
        return;
    }
    unk_B = crate::gl!(mplayInfo.unk_B);
    if unk_B == 0
        || (crate::gl!(mplayInfo.songHeader).is_null()
            || crate::gl!((crate::gl!(mplayInfo.tracks).r()).flags) as i32 & MPT_FLG_START == 0)
            && (crate::gl!(mplayInfo.status) & MUSICPLAYER_STATUS_TRACK == 0
                || crate::gl!(mplayInfo.status) & MUSICPLAYER_STATUS_PAUSE != 0)
        || crate::gl!(mplayInfo.priority) <= (*songHeader).priority
    {
        crate::gl!(mplayInfo.ident += 1);
        crate::gl!(mplayInfo.status = 0);
        crate::gl!(mplayInfo.songHeader = songHeader);
        crate::gl!(mplayInfo.tone = (*songHeader).tone);
        crate::gl!(mplayInfo.priority = (*songHeader).priority);
        crate::gl!(mplayInfo.clock = 0);
        crate::gl!(mplayInfo.tempoD = 150);
        crate::gl!(mplayInfo.tempoI = 150);
        crate::gl!(mplayInfo.tempoU = 0x100);
        crate::gl!(mplayInfo.tempoC = 0);
        crate::gl!(mplayInfo.fadeOI = 0);
        i = 0;
        track = crate::gl!(mplayInfo.tracks).cast();
        while i < (*songHeader).trackCount as i32 && i < crate::gl!(mplayInfo.trackCount) as i32 {
            TrackStop(mplayInfo, track.r());
            (*track).flags = 192;
            (*track).chan = crate::global::Link::NULL;
            (*track).cmdPtr = (*songHeader).part[i];
            i += 1;
            track = track.at(1);
        }
        while i < crate::gl!(mplayInfo.trackCount) as i32 {
            TrackStop(mplayInfo, track.r());
            (*track).flags = 0;
            i += 1;
            track = track.at(1);
        }
        if (*songHeader).reverb as i32 & SOUND_MODE_REVERB_SET != 0 {
            m4aSoundMode((*songHeader).reverb as u32);
        }
        crate::gl!(mplayInfo.ident = ID_NUMBER);
    }
}
#[unsafe(no_mangle)]
pub fn m4aMPlayStop(mplayInfo: crate::global::Ref<MusicPlayerInfo>) {
    if crate::gl!(mplayInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(mplayInfo.ident += 1);
    crate::gl!(mplayInfo.status |= MUSICPLAYER_STATUS_PAUSE);
    let mut i: i32 = crate::gl!(mplayInfo.trackCount) as i32;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::gl!(mplayInfo.tracks).cast();
    while i > 0 {
        TrackStop(mplayInfo, track.r());
        i -= 1;
        track = track.at(1);
    }
    crate::gl!(mplayInfo.ident = ID_NUMBER);
}
pub fn FadeOutBody(mplayInfo: crate::global::Ref<MusicPlayerInfo>) {
    let mut i: i32 = 0;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::global::Link::NULL;
    let mut fadeOV: u16 = 0;
    if crate::gl!(mplayInfo.fadeOI) == 0 {
        return;
    }
    if ({
        crate::gl!(mplayInfo.fadeOC -= 1);
        crate::gl!(mplayInfo.fadeOC)
    }) != 0
    {
        return;
    }
    crate::gl!(mplayInfo.fadeOC = crate::gl!(mplayInfo.fadeOI));
    if crate::gl!(mplayInfo.fadeOV) as i32 & FADE_IN != 0 {
        if ({
            crate::gl!(mplayInfo.fadeOV += 16);
            crate::gl!(mplayInfo.fadeOV)
        }) >= 256
        {
            crate::gl!(mplayInfo.fadeOV = 256);
            crate::gl!(mplayInfo.fadeOI = 0);
        }
    } else {
        if ({
            crate::gl!(mplayInfo.fadeOV -= 16);
            crate::gl!(mplayInfo.fadeOV)
        }) as i16
            <= 0
        {
            i = crate::gl!(mplayInfo.trackCount) as i32;
            track = crate::gl!(mplayInfo.tracks).cast();
            while i > 0 {
                TrackStop(mplayInfo, track.r());
                let mut val: u32 = TEMPORARY_FADE;
                fadeOV = crate::gl!(mplayInfo.fadeOV);
                val &= fadeOV as u32;
                if val == 0 {
                    (*track).flags = 0;
                }
                i -= 1;
                track = track.at(1);
            }
            if crate::gl!(mplayInfo.fadeOV) as i32 & TEMPORARY_FADE as i32 != 0 {
                crate::gl!(mplayInfo.status |= MUSICPLAYER_STATUS_PAUSE);
            } else {
                crate::gl!(mplayInfo.status = MUSICPLAYER_STATUS_PAUSE);
            }
            crate::gl!(mplayInfo.fadeOI = 0);
            return;
        }
    }
    i = crate::gl!(mplayInfo.trackCount) as i32;
    track = crate::gl!(mplayInfo.tracks).cast();
    while i > 0 {
        if (*track).flags as i32 & MPT_FLG_EXIST != 0 {
            fadeOV = crate::gl!(mplayInfo.fadeOV);
            (*track).volX = (fadeOV >> 2) as u8;
            (*track).flags |= MPT_FLG_VOLCHG;
        }
        i -= 1;
        track = track.at(1);
    }
}
pub fn TrkVolPitSet(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    if crate::gl!(track.flags) as i32 & MPT_FLG_VOLSET != 0 {
        let mut x: i32 =
            ((crate::gl!(track.vol) as u32 * crate::gl!(track.volX) as u32) >> 5) as i32;
        if crate::gl!(track.modT) == 1 {
            x = ((x as u32 * (crate::gl!(track.modM) as u32 + 128)) >> 7) as i32;
        }
        let mut y: i32 = 2 * crate::gl!(track.pan) as i32 + crate::gl!(track.panX) as i32;
        if crate::gl!(track.modT) == 2 {
            y += crate::gl!(track.modM) as i32;
        }
        if y < -128 {
            y = -128;
        } else if y > 127 {
            y = 127;
        }
        crate::gl!(track.volMR = (((y as u32 + 128) * x as u32) >> 8) as u8);
        crate::gl!(track.volML = (((127 - y as u32) * x as u32) >> 8) as u8);
    }
    if crate::gl!(track.flags) as i32 & MPT_FLG_PITSET != 0 {
        let bend: i32 = crate::gl!(track.bend) as i32 * crate::gl!(track.bendRange) as i32;
        let mut x: i32 = (crate::gl!(track.tune) as i32 + bend) * 4
            + ((crate::gl!(track.keyShift) as i32) << 8)
            + ((crate::gl!(track.keyShiftX) as i32) << 8)
            + crate::gl!(track.pitX) as i32;
        if crate::gl!(track.modT) == 0 {
            x += 16 * crate::gl!(track.modM) as i32;
        }
        crate::gl!(track.keyM = (x >> 8) as u8);
        crate::gl!(track.pitM = x as u8);
    }
    crate::gl!(track.flags &= 250);
}
pub fn MidiKeyToCgbFreq(chanNum: u8, mut key: u8, mut fineAdjust: u8) -> u32 {
    if chanNum == 4 {
        if key <= 20 {
            key = 0;
        } else {
            key -= 21;
            if key > 59 {
                key = 59;
            }
        }
        return (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::m4a_tables::gNoiseTable))[key]
            as u32;
    } else {
        if key <= 35 {
            fineAdjust = 0;
            key = 0;
        } else {
            key -= 36;
            if key > 130 {
                key = 130;
                fineAdjust = 255;
            }
        }
        let mut val1: i32 =
            (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::m4a_tables::gCgbScaleTable))[key]
                as i32;
        val1 = shr_i32(
            (*crate::c::view::<CArray<i16, 0>, _>(&crate::data::m4a_tables::gCgbFreqTable))
                [val1 & 0xF] as i32,
            (val1 >> 4) as u32,
        );
        let mut val2: i32 =
            (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::m4a_tables::gCgbScaleTable))
                [key as i32 + 1] as i32;
        val2 = shr_i32(
            (*crate::c::view::<CArray<i16, 0>, _>(&crate::data::m4a_tables::gCgbFreqTable))
                [val2 & 0xF] as i32,
            (val2 >> 4) as u32,
        );
        return val1 as u32 + ((fineAdjust as i32 * (val2 - val1)) >> 8) as u32 + 2048;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn CgbOscOff(chanNum: u8) {
    match chanNum {
        1 => {
            crate::global::Link::<u8>::io(67108963_).write_volatile(8);
            crate::global::Link::<u8>::io(67108965_).write_volatile(0x80);
        }
        2 => {
            crate::global::Link::<u8>::io(67108969_).write_volatile(8);
            crate::global::Link::<u8>::io(67108973_).write_volatile(0x80);
        }
        3 => {
            crate::global::Link::<u8>::io(67108976_).write_volatile(0);
        }
        _ => {
            crate::global::Link::<u8>::io(67108985_).write_volatile(8);
            crate::global::Link::<u8>::io(67108989_).write_volatile(0x80);
        }
    }
}
fn CgbPan(chan: &crate::global::Global<CgbChannel>) -> i32 {
    let mut rightVolume: u32 = crate::gl!(chan.rightVolume) as u32;
    let mut leftVolume: u32 = crate::gl!(chan.leftVolume) as u32;
    if ({
        rightVolume = rightVolume as u8 as u32;
        rightVolume
    }) >= ({
        leftVolume = leftVolume as u8 as u32;
        leftVolume
    }) {
        if rightVolume / 2 >= leftVolume {
            crate::gl!(chan.pan = 0x0F);
            return 1;
        }
    } else {
        if leftVolume / 2 >= rightVolume {
            crate::gl!(chan.pan = 0xF0);
            return 1;
        }
    }
    0
}
pub fn CgbModVol(chan: &crate::global::Global<CgbChannel>) {
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    if crate::gl!(soundInfo.mode) as i32 & 1 != 0 || CgbPan(chan) == 0 {
        crate::gl!(chan.pan = 0xFF);
        crate::gl!(
            chan.envelopeGoal = crate::gl!(chan.leftVolume) as u32 as u8
                + crate::gl!(chan.rightVolume) as u32 as u8
        );
        crate::gl!(chan.envelopeGoal = (crate::gl!(chan.envelopeGoal) as i32 / 16) as u8);
    } else {
        crate::gl!(
            chan.envelopeGoal = crate::gl!(chan.leftVolume) as u32 as u8
                + crate::gl!(chan.rightVolume) as u32 as u8
        );
        crate::gl!(chan.envelopeGoal = (crate::gl!(chan.envelopeGoal) as i32 / 16) as u8);
        if crate::gl!(chan.envelopeGoal) > 15 {
            crate::gl!(chan.envelopeGoal = 15);
        }
    }
    crate::gl!(
        chan.sustainGoal =
            ((crate::gl!(chan.envelopeGoal) as i32 * crate::gl!(chan.sustain) as i32 + 15) >> 4)
                as u8
    );
    crate::gl!(chan.pan &= crate::gl!(chan.panMask));
}
// hand-written: tools/rustport/overrides/m4a/CgbSound.rs
// c2rs-uses: CgbModVol CgbOscOff gCgb3Vol
/// `CgbSound`: the GB-compatible (CGB) sound channels, once per frame.
///
/// The C jumps between labels in different branches (`goto oscillator_off`
/// into an `else if`, `goto init_env_step_time_dir` into a switch's
/// `default`...). Here each label is a state of a small machine; the order
/// of hardware writes is the C's. Offsets are GCC-probed:
/// struct CgbChannel (0x40 bytes) and SoundInfo.c15 @0xA / cgbChans @0x1C.
pub fn CgbSound() {
    #[derive(Clone, Copy)]
    enum S {
        Entry,
        StepRepeat,
        PseudoechoStart,
        Sustain,
        SustainStart,
        DecayStart,
        OscOff,
        StepComplete,
        EnvComplete,
        ChannelComplete,
    }
    // struct CgbChannel
    const STATUS: usize = 0x00;
    const TYPE: usize = 0x01;
    const ATTACK: usize = 0x04;
    const DECAY: usize = 0x05;
    const SUSTAIN: usize = 0x06;
    const RELEASE: usize = 0x07;
    const ENV_VOLUME: usize = 0x09;
    const ENV_GOAL: usize = 0x0A;
    const ENV_COUNTER: usize = 0x0B;
    const ECHO_VOLUME: usize = 0x0C;
    const ECHO_LENGTH: usize = 0x0D;
    const SUSTAIN_GOAL: usize = 0x19;
    const N4: usize = 0x1A;
    const PAN: usize = 0x1B;
    const PAN_MASK: usize = 0x1C;
    const MODIFY: usize = 0x1D;
    const LENGTH: usize = 0x1E;
    const SWEEP: usize = 0x1F;
    const FREQUENCY: usize = 0x20;
    const WAVE_POINTER: usize = 0x24;
    const CURRENT_POINTER: usize = 0x28;
    const CHANNEL_SIZE: usize = 0x40;
    // flags
    const SF_ON: u8 = 0xC7;
    const SF_START: u8 = 0x80;
    const SF_STOP: u8 = 0x40;
    const SF_IEC: u8 = 0x04;
    const SF_ENV: u8 = 0x03;
    const SF_ENV_ATTACK: u8 = 0x03;
    const SF_ENV_RELEASE: u8 = 0x00;
    const SF_ENV_SUSTAIN: u8 = 0x01;
    const SF_ENV_DECAY: u8 = 0x02;
    const MO_PIT: u8 = 0x02;
    const MO_VOL: u8 = 0x01;
    const ENV_DIR_INC: i32 = 0x08;
    const ENV_DIR_DEC: i32 = 0x00;
    const TONEDATA_TYPE_FIX: u8 = 0x08;
    const REG_NR51: crate::global::Link<u8> = crate::global::Link::<u8>::io(0x0400_0081);
    const REG_SOUNDBIAS_H: crate::global::Link<u8> = crate::global::Link::<u8>::io(0x0400_0089);
    const REG_WAVE_RAM0: crate::global::Link<u32> = crate::global::Link::<u32>::io(0x0400_0090);

    {
        let sound_info = unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (0x0300_7FF0 as *const *mut u8).read()
        };
        let c15 = unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            sound_info.add(0x0A)
        };
        if unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            c15.read()
        } != 0
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                c15.write(c15.read().wrapping_sub(1))
            };
        } else {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                c15.write(14)
            };
        }

        let mut ch: i32 = 1;
        // soundInfo->cgbChans is a pointer (to gCgbChans), not the field.
        let mut chan = unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            sound_info
                .add(0x1C)
                .cast::<crate::global::Link<u8>>()
                .read()
        };
        while ch <= 4 {
            let c = chan;
            let get = |off: usize| c.add(off).read();
            let set = |off: usize, v: u8| c.add(off).write(v);

            if get(STATUS) & SF_ON == 0 {
                ch += 1;
                chan = chan.add(CHANNEL_SIZE);
                continue;
            }

            // 1. hardware channel registers
            let (nrx0, nrx1, nrx2, nrx3, nrx4): (*mut u8, *mut u8, *mut u8, *mut u8, *mut u8) =
                match ch {
                    1 => (
                        0x0400_0060 as _,
                        0x0400_0062 as _,
                        0x0400_0063 as _,
                        0x0400_0064 as _,
                        0x0400_0065 as _,
                    ),
                    2 => (
                        0x0400_0061 as _,
                        0x0400_0068 as _,
                        0x0400_0069 as _,
                        0x0400_006C as _,
                        0x0400_006D as _,
                    ),
                    3 => (
                        0x0400_0070 as _,
                        0x0400_0072 as _,
                        0x0400_0073 as _,
                        0x0400_0074 as _,
                        0x0400_0075 as _,
                    ),
                    _ => (
                        0x0400_0071 as _,
                        0x0400_0078 as _,
                        0x0400_0079 as _,
                        0x0400_007C as _,
                        0x0400_007D as _,
                    ),
                };
            let wr = |p: crate::global::Link<u8>, v: u8| p.write_volatile(v);

            let mut prev_c15: i32 = i32::from(unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                c15.read()
            });
            let mut env: i32 = i32::from(unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                nrx2.read_volatile()
            });
            let mut state = S::Entry;

            loop {
                match state {
                    S::Entry => {
                        let sf = get(STATUS);
                        if sf & SF_START != 0 {
                            if sf & SF_STOP == 0 {
                                set(STATUS, SF_ENV_ATTACK);
                                set(MODIFY, MO_PIT | MO_VOL);
                                CgbModVol(c.seen());
                                let wave = c
                                    .add(WAVE_POINTER)
                                    .cast::<crate::global::Link<u32>>()
                                    .read();
                                let init_env = match ch {
                                    1 | 2 => {
                                        if ch == 1 {
                                            wr(
                                                unsafe {
                                                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                                    crate::global::Link::new(nrx0)
                                                },
                                                get(SWEEP),
                                            );
                                        }
                                        wr(
                                            unsafe {
                                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                                crate::global::Link::new(nrx1)
                                            },
                                            ((wave.addr() as u32) << 6)
                                                .wrapping_add(u32::from(get(LENGTH)))
                                                as u8,
                                        );
                                        true
                                    }
                                    3 => {
                                        let current = c
                                            .add(CURRENT_POINTER)
                                            .cast::<crate::global::Link<u32>>()
                                            .read();
                                        if wave != current {
                                            wr(
                                                unsafe {
                                                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                                    crate::global::Link::new(nrx0)
                                                },
                                                0x40,
                                            );
                                            REG_WAVE_RAM0.write_volatile(wave.read());
                                            REG_WAVE_RAM0.add(1).write_volatile(wave.add(1).read());
                                            REG_WAVE_RAM0.add(2).write_volatile(wave.add(2).read());
                                            REG_WAVE_RAM0.add(3).write_volatile(wave.add(3).read());
                                            c.add(CURRENT_POINTER)
                                                .cast::<crate::global::Link<u32>>()
                                                .write(wave);
                                        }
                                        wr(
                                            unsafe {
                                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                                crate::global::Link::new(nrx0)
                                            },
                                            0,
                                        );
                                        wr(
                                            unsafe {
                                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                                crate::global::Link::new(nrx1)
                                            },
                                            get(LENGTH),
                                        );
                                        set(N4, if get(LENGTH) != 0 { 0xC0 } else { 0x80 });
                                        false
                                    }
                                    _ => {
                                        wr(
                                            unsafe {
                                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                                crate::global::Link::new(nrx1)
                                            },
                                            get(LENGTH),
                                        );
                                        wr(
                                            unsafe {
                                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                                crate::global::Link::new(nrx3)
                                            },
                                            ((wave.addr() as u32) << 3) as u8,
                                        );
                                        true
                                    }
                                };
                                if init_env {
                                    // init_env_step_time_dir:
                                    env = i32::from(get(ATTACK)) + ENV_DIR_INC;
                                    set(N4, if get(LENGTH) != 0 { 0x40 } else { 0x00 });
                                }
                                set(ENV_COUNTER, get(ATTACK));
                                if get(ATTACK) as i8 != 0 {
                                    set(ENV_VOLUME, 0);
                                    state = S::StepComplete;
                                } else {
                                    // skip attack phase if attack is instantaneous (=0)
                                    state = S::DecayStart;
                                }
                            } else {
                                state = S::OscOff;
                            }
                        } else if sf & SF_IEC != 0 {
                            set(ECHO_LENGTH, get(ECHO_LENGTH).wrapping_sub(1));
                            state = if get(ECHO_LENGTH) as i8 <= 0 {
                                S::OscOff
                            } else {
                                S::EnvComplete
                            };
                        } else if sf & SF_STOP != 0 && sf & SF_ENV != 0 {
                            set(STATUS, sf & !SF_ENV);
                            set(ENV_COUNTER, get(RELEASE));
                            if get(RELEASE) as i8 != 0 {
                                set(MODIFY, get(MODIFY) | MO_VOL);
                                if ch != 3 {
                                    env = i32::from(get(RELEASE)) | ENV_DIR_DEC;
                                }
                                state = S::StepComplete;
                            } else {
                                state = S::PseudoechoStart;
                            }
                        } else {
                            state = S::StepRepeat;
                        }
                    }
                    S::StepRepeat => {
                        state = S::StepComplete;
                        if get(ENV_COUNTER) == 0 {
                            if ch == 3 {
                                set(MODIFY, get(MODIFY) | MO_VOL);
                            }
                            CgbModVol(c.seen());
                            match get(STATUS) & SF_ENV {
                                SF_ENV_RELEASE => {
                                    set(ENV_VOLUME, get(ENV_VOLUME).wrapping_sub(1));
                                    if get(ENV_VOLUME) as i8 <= 0 {
                                        state = S::PseudoechoStart;
                                    } else {
                                        set(ENV_COUNTER, get(RELEASE));
                                    }
                                }
                                SF_ENV_SUSTAIN => state = S::Sustain,
                                SF_ENV_DECAY => {
                                    set(ENV_VOLUME, get(ENV_VOLUME).wrapping_sub(1));
                                    let volume = i32::from(get(ENV_VOLUME) as i8);
                                    let goal = i32::from(get(SUSTAIN_GOAL) as i8);
                                    if volume <= goal {
                                        state = S::SustainStart;
                                    } else {
                                        set(ENV_COUNTER, get(DECAY));
                                    }
                                }
                                _ => {
                                    set(ENV_VOLUME, get(ENV_VOLUME).wrapping_add(1));
                                    if get(ENV_VOLUME) >= get(ENV_GOAL) {
                                        state = S::DecayStart;
                                    } else {
                                        set(ENV_COUNTER, get(ATTACK));
                                    }
                                }
                            }
                        }
                    }
                    S::PseudoechoStart => {
                        let v =
                            (u32::from(get(ENV_GOAL)) * u32::from(get(ECHO_VOLUME)) + 0xFF) >> 8;
                        set(ENV_VOLUME, v as u8);
                        if get(ENV_VOLUME) != 0 {
                            set(STATUS, get(STATUS) | SF_IEC);
                            set(MODIFY, get(MODIFY) | MO_VOL);
                            if ch != 3 {
                                env = ENV_DIR_INC;
                            }
                            state = S::EnvComplete;
                        } else {
                            state = S::OscOff;
                        }
                    }
                    S::Sustain => {
                        set(ENV_VOLUME, get(SUSTAIN_GOAL));
                        set(ENV_COUNTER, 7);
                        state = S::StepComplete;
                    }
                    S::SustainStart => {
                        if get(SUSTAIN) == 0 {
                            set(STATUS, get(STATUS) & !SF_ENV);
                            state = S::PseudoechoStart;
                        } else {
                            set(STATUS, get(STATUS).wrapping_sub(1));
                            set(MODIFY, get(MODIFY) | MO_VOL);
                            if ch != 3 {
                                env = ENV_DIR_INC;
                            }
                            state = S::Sustain;
                        }
                    }
                    S::DecayStart => {
                        set(STATUS, get(STATUS).wrapping_sub(1));
                        set(ENV_COUNTER, get(DECAY));
                        if get(ENV_COUNTER) != 0 {
                            set(MODIFY, get(MODIFY) | MO_VOL);
                            set(ENV_VOLUME, get(ENV_GOAL));
                            if ch != 3 {
                                env = i32::from(get(DECAY)) | ENV_DIR_DEC;
                            }
                            state = S::StepComplete;
                        } else {
                            state = S::SustainStart;
                        }
                    }
                    S::OscOff => {
                        CgbOscOff(ch as u8);
                        set(STATUS, 0);
                        state = S::ChannelComplete;
                    }
                    S::StepComplete => {
                        // every 15 frames the envelope is stepped twice to keep
                        // up with the hardware envelope rate (1/64 s)
                        set(ENV_COUNTER, get(ENV_COUNTER).wrapping_sub(1));
                        if prev_c15 == 0 {
                            prev_c15 -= 1;
                            state = S::StepRepeat;
                        } else {
                            state = S::EnvComplete;
                        }
                    }
                    S::EnvComplete => {
                        // 3. pitch
                        if get(MODIFY) & MO_PIT != 0 {
                            let freq = c.add(FREQUENCY).cast::<u32>();
                            if ch < 4 && get(TYPE) & TONEDATA_TYPE_FIX != 0 {
                                let dac_pwm_rate = i32::from(REG_SOUNDBIAS_H.read_volatile());
                                if dac_pwm_rate < 0x40 {
                                    freq.write(freq.read().wrapping_add(2) & 0x7FC);
                                } else if dac_pwm_rate < 0x80 {
                                    freq.write(freq.read().wrapping_add(1) & 0x7FE);
                                }
                            }
                            if ch != 4 {
                                wr(
                                    unsafe {
                                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                        crate::global::Link::new(nrx3)
                                    },
                                    freq.read() as u8,
                                );
                            } else {
                                wr(
                                    unsafe {
                                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                        crate::global::Link::new(nrx3)
                                    },
                                    (unsafe {
                                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                                        nrx3.read_volatile()
                                    } & 0x08)
                                        | freq.read() as u8,
                                );
                            }
                            set(
                                N4,
                                (get(N4) & 0xC0).wrapping_add(c.add(FREQUENCY + 1).read()),
                            );
                            wr(
                                unsafe {
                                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                    crate::global::Link::new(nrx4)
                                },
                                get(N4),
                            );
                        }
                        // 4. envelope and volume
                        if get(MODIFY) & MO_VOL != 0 {
                            let nr51 = REG_NR51.read_volatile();
                            wr(REG_NR51, (nr51 & !get(PAN_MASK)) | get(PAN));
                            if ch == 3 {
                                let table = (&raw const (*crate::c::view::<CArray<u8, 0>, _>(
                                    &crate::data::m4a_tables::gCgb3Vol,
                                )))
                                    .cast::<u8>();
                                wr(
                                    unsafe {
                                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                        crate::global::Link::new(nrx2)
                                    },
                                    unsafe {
                                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                                        table.add(usize::from(get(ENV_VOLUME))).read()
                                    },
                                );
                                if get(N4) & 0x80 != 0 {
                                    wr(
                                        unsafe {
                                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                            crate::global::Link::new(nrx0)
                                        },
                                        0x80,
                                    );
                                    wr(
                                        unsafe {
                                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                            crate::global::Link::new(nrx4)
                                        },
                                        get(N4),
                                    );
                                    set(N4, get(N4) & 0x7F);
                                }
                            } else {
                                let env_mask = 0xF;
                                wr(
                                    unsafe {
                                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                        crate::global::Link::new(nrx2)
                                    },
                                    ((env & env_mask) + (i32::from(get(ENV_VOLUME)) << 4)) as u8,
                                );
                                wr(
                                    unsafe {
                                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                        crate::global::Link::new(nrx4)
                                    },
                                    get(N4) | 0x80,
                                );
                                if ch == 1
                                    && unsafe {
                                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                                        nrx0.read_volatile()
                                    } & 0x08
                                        == 0
                                {
                                    wr(
                                        unsafe {
                                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                            crate::global::Link::new(nrx4)
                                        },
                                        get(N4) | 0x80,
                                    );
                                }
                            }
                        }
                        state = S::ChannelComplete;
                    }
                    S::ChannelComplete => {
                        set(MODIFY, 0);
                        break;
                    }
                }
            }

            ch += 1;
            chan = chan.add(CHANNEL_SIZE);
        }
    }
}

pub fn m4aMPlayTempoControl(mplayInfo: &crate::global::Global<MusicPlayerInfo>, tempo: u16) {
    if crate::gl!(mplayInfo.ident) == ID_NUMBER {
        crate::gl!(mplayInfo.ident += 1);
        crate::gl!(mplayInfo.tempoU = tempo);
        crate::gl!(
            mplayInfo.tempoI = ((crate::gl!(mplayInfo.tempoD) as i32
                * crate::gl!(mplayInfo.tempoU) as i32)
                >> 8) as u16
        );
        crate::gl!(mplayInfo.ident = ID_NUMBER);
    }
}
pub fn m4aMPlayVolumeControl(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    trackBits: u16,
    volume: u16,
) {
    if crate::gl!(mplayInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(mplayInfo.ident += 1);
    let mut i: i32 = crate::gl!(mplayInfo.trackCount) as i32;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::gl!(mplayInfo.tracks).cast();
    let mut bit: u32 = 1;
    while i > 0 {
        if trackBits as u32 & bit != 0 && (*track).flags as i32 & MPT_FLG_EXIST != 0 {
            (*track).volX = (volume as i32 / 4) as u8;
            (*track).flags |= MPT_FLG_VOLCHG;
        }
        i -= 1;
        track = track.at(1);
        bit <<= 1;
    }
    crate::gl!(mplayInfo.ident = ID_NUMBER);
}
pub fn m4aMPlayPitchControl(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    trackBits: u16,
    pitch: i16,
) {
    if crate::gl!(mplayInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(mplayInfo.ident += 1);
    let mut i: i32 = crate::gl!(mplayInfo.trackCount) as i32;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::gl!(mplayInfo.tracks).cast();
    let mut bit: u32 = 1;
    while i > 0 {
        if trackBits as u32 & bit != 0 && (*track).flags as i32 & MPT_FLG_EXIST != 0 {
            (*track).keyShiftX = (pitch >> 8) as i8;
            (*track).pitX = pitch as u8;
            (*track).flags |= MPT_FLG_PITCHG;
        }
        i -= 1;
        track = track.at(1);
        bit <<= 1;
    }
    crate::gl!(mplayInfo.ident = ID_NUMBER);
}
pub fn m4aMPlayPanpotControl(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    trackBits: u16,
    pan: i8,
) {
    if crate::gl!(mplayInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(mplayInfo.ident += 1);
    let mut i: i32 = crate::gl!(mplayInfo.trackCount) as i32;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::gl!(mplayInfo.tracks).cast();
    let mut bit: u32 = 1;
    while i > 0 {
        if trackBits as u32 & bit != 0 && (*track).flags as i32 & MPT_FLG_EXIST != 0 {
            (*track).panX = pan;
            (*track).flags |= MPT_FLG_VOLCHG;
        }
        i -= 1;
        track = track.at(1);
        bit <<= 1;
    }
    crate::gl!(mplayInfo.ident = ID_NUMBER);
}
pub fn ClearModM(track: &crate::global::Global<MusicPlayerTrack>) {
    crate::gl!(track.lfoSpeedC = 0);
    crate::gl!(track.modM = 0);
    if crate::gl!(track.modT) == 0 {
        crate::gl!(track.flags |= MPT_FLG_PITCHG);
    } else {
        crate::gl!(track.flags |= MPT_FLG_VOLCHG);
    }
}
pub fn m4aMPlayModDepthSet(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    trackBits: u16,
    modDepth: u8,
) {
    if crate::gl!(mplayInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(mplayInfo.ident += 1);
    let mut i: i32 = crate::gl!(mplayInfo.trackCount) as i32;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::gl!(mplayInfo.tracks).cast();
    let mut bit: u32 = 1;
    while i > 0 {
        if trackBits as u32 & bit != 0 && (*track).flags as i32 & MPT_FLG_EXIST != 0 {
            (*track).r#mod = modDepth;
            if (*track).r#mod == 0 {
                ClearModM(track.r());
            }
        }
        i -= 1;
        track = track.at(1);
        bit <<= 1;
    }
    crate::gl!(mplayInfo.ident = ID_NUMBER);
}
pub fn m4aMPlayLFOSpeedSet(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    trackBits: u16,
    lfoSpeed: u8,
) {
    if crate::gl!(mplayInfo.ident) != ID_NUMBER {
        return;
    }
    crate::gl!(mplayInfo.ident += 1);
    let mut i: i32 = crate::gl!(mplayInfo.trackCount) as i32;
    let mut track: crate::global::Loan<'_, MusicPlayerTrack> = crate::gl!(mplayInfo.tracks).cast();
    let mut bit: u32 = 1;
    while i > 0 {
        if trackBits as u32 & bit != 0 && (*track).flags as i32 & MPT_FLG_EXIST != 0 {
            (*track).lfoSpeed = lfoSpeed;
            if (*track).lfoSpeed == 0 {
                ClearModM(track.r());
            }
        }
        i -= 1;
        track = track.at(1);
        bit <<= 1;
    }
    crate::gl!(mplayInfo.ident = ID_NUMBER);
}
pub fn ply_memacc(
    mplayInfo: crate::global::Ref<MusicPlayerInfo>,
    track: crate::global::Ref<MusicPlayerTrack>,
) {
    let op: u32 = *crate::gl!(track.cmdPtr) as u32;
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
    let mut addr: crate::global::Loan<'_, u8> = crate::gl!(mplayInfo.memAccArea)
        .at(*crate::gl!(track.cmdPtr))
        .cast();
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
    let data: u8 = *crate::gl!(track.cmdPtr);
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
    'cond_false: {
        'cond_true: {
            match op {
                0 => {
                    *addr = data;
                    return;
                }
                1 => {
                    *addr += data;
                    return;
                }
                2 => {
                    *addr -= data;
                    return;
                }
                3 => {
                    *addr = *crate::gl!(mplayInfo.memAccArea).at(data);
                    return;
                }
                4 => {
                    *addr += *crate::gl!(mplayInfo.memAccArea).at(data);
                    return;
                }
                5 => {
                    *addr -= *crate::gl!(mplayInfo.memAccArea).at(data);
                    return;
                }
                6 => {
                    if *addr == data {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                7 => {
                    if *addr != data {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                8 => {
                    if *addr > data {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                9 => {
                    if *addr >= data {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                10 => {
                    if *addr <= data {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                11 => {
                    if *addr < data {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                12 => {
                    if *addr == *crate::gl!(mplayInfo.memAccArea).at(data) {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                13 => {
                    if *addr != *crate::gl!(mplayInfo.memAccArea).at(data) {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                14 => {
                    if *addr > *crate::gl!(mplayInfo.memAccArea).at(data) {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                15 => {
                    if *addr >= *crate::gl!(mplayInfo.memAccArea).at(data) {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                16 => {
                    if *addr <= *crate::gl!(mplayInfo.memAccArea).at(data) {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                17 => {
                    if *addr < *crate::gl!(mplayInfo.memAccArea).at(data) {
                        break 'cond_true;
                    } else {
                        break 'cond_false;
                    }
                    return;
                }
                _ => {
                    return;
                }
            }
        }
        (unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                _,
                fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
            >(crate::gl!(gMPlayJumpTable[1]).unwrap_or_else(|| crate::c::missing()))
        })(mplayInfo, track);
        return;
    }
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(4));
}
pub fn ply_xcmd(
    mplayInfo: crate::global::Ref<MusicPlayerInfo>,
    track: crate::global::Ref<MusicPlayerTrack>,
) {
    let n: u32 = *crate::gl!(track.cmdPtr) as u32;
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
    (*crate::global::Rom::of(&crate::data::m4a_tables::gXcmdTable).cast::<CArray<
        Option<fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>)>,
        0,
    >>())[n]
        .unwrap_or_else(|| crate::c::missing())(mplayInfo, track);
}
pub fn ply_xxx(
    mplayInfo: crate::global::Ref<MusicPlayerInfo>,
    track: crate::global::Ref<MusicPlayerTrack>,
) {
    (unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<
            _,
            fn(crate::global::Ref<MusicPlayerInfo>, crate::global::Ref<MusicPlayerTrack>),
        >(crate::gl!(gMPlayJumpTable[0]).unwrap_or_else(|| crate::c::missing()))
    })(mplayInfo, track);
}
pub fn ply_xwave(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    let mut wav: u32 = 0;
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr) as u32;
        byte <<= 0;
        wav &= 0xffffff00;
        wav |= byte;
    }
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr).at(1) as u32;
        byte <<= 8;
        wav &= 0xffff00ff;
        wav |= byte;
    }
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr).at(2) as u32;
        byte <<= 16;
        wav &= 0xff00ffff;
        wav |= byte;
    }
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr).at(3) as u32;
        byte <<= 24;
        wav &= 0xffffff;
        wav |= byte;
    }
    crate::gl!(
        track.tone.wav = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(wav as usize as *mut WaveData)
        }
    );
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(4));
}
pub fn ply_xtype(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.tone.r#type = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xatta(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.tone.attack = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xdeca(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.tone.decay = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xsust(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.tone.sustain = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xrele(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.tone.release = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xiecv(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.pseudoEchoVolume = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xiecl(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.pseudoEchoLength = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xleng(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.tone.length = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xswee(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    crate::gl!(track.tone.pan_sweep = *crate::gl!(track.cmdPtr));
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(1));
}
pub fn ply_xwait(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    let mut len: u32 = 0;
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr) as u32;
        byte <<= 0;
        len &= 0xffffff00;
        len |= byte;
    }
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr).at(1) as u32;
        byte <<= 8;
        len &= 0xffff00ff;
        len |= byte;
    }
    if crate::gl!(track.timer) < len as u16 {
        crate::gl!(track.timer += 1);
        crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(-2));
        crate::gl!(track.wait = 1);
    } else {
        crate::gl!(track.timer = 0);
        crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(2));
    }
}
pub fn ply_xcmd_0D(
    mplayInfo: &crate::global::Global<MusicPlayerInfo>,
    track: &crate::global::Global<MusicPlayerTrack>,
) {
    let mut unk: u32 = 0;
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr) as u32;
        byte <<= 0;
        unk &= 0xffffff00;
        unk |= byte;
    }
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr).at(1) as u32;
        byte <<= 8;
        unk &= 0xffff00ff;
        unk |= byte;
    }
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr).at(2) as u32;
        byte <<= 16;
        unk &= 0xff00ffff;
        unk |= byte;
    }
    {
        let mut byte: u32 = *crate::gl!(track.cmdPtr).at(3) as u32;
        byte <<= 24;
        unk &= 0xffffff;
        unk |= byte;
    }
    crate::gl!(track.unk_3C = unk);
    crate::gl!(track.cmdPtr = crate::gl!(track.cmdPtr).at(4));
}
pub fn DummyFunc() {}
pub fn SetPokemonCryTone(
    tone: crate::global::Ref<ToneData>,
) -> crate::global::Link<MusicPlayerInfo> {
    let mut maxClock: u32 = 0;
    let mut maxClockIndex: i32 = 0;
    let mut i: i32 = 0;
    'start_song: {
        for i in 0..MAX_POKEMON_CRIES {
            let track: crate::global::Loan<'_, MusicPlayerTrack> = {
                let gl_i1 = i * 2;
                crate::global::Loan::to(crate::gl!(&gPokemonCryTracks[gl_i1])).cast()
            };
            if (*track).flags == 0
                && ((*track).chan.is_null()
                    || crate::gl!(((*track).chan.r()).track).ptr() != track.ptr())
            {
                break 'start_song;
            }
            if maxClock < crate::gl!(gPokemonCryMusicPlayers[i].clock) {
                maxClock = crate::gl!(gPokemonCryMusicPlayers[i].clock);
                maxClockIndex = i;
            }
        }
        i = maxClockIndex;
    }
    let mplayInfo: &crate::global::Global<MusicPlayerInfo> =
        crate::gl!(&gPokemonCryMusicPlayers[i]);
    crate::gl!(mplayInfo.ident += 1);
    crate::gl!(gPokemonCrySongs[i] = crate::gl!(gPokemonCrySong));
    crate::gl!(gPokemonCrySongs[i].tone = crate::global::Loan::to(tone));
    crate::gl!(
        gPokemonCrySongs[i].part[0] =
            crate::global::Loan::to(crate::gl!(&gPokemonCrySongs[i].part0))
    );
    crate::gl!(
        gPokemonCrySongs[i].part[1] =
            crate::global::Loan::to(crate::gl!(&gPokemonCrySongs[i].part1))
    );
    crate::gl!(
        gPokemonCrySongs[i].gotoTarget = crate::gl!(&raw gPokemonCrySongs[i].cont) as usize as u32
    );
    crate::gl!(mplayInfo.ident = ID_NUMBER);
    MPlayStart(
        mplayInfo,
        crate::global::Loan::to(crate::gl!(&gPokemonCrySongs[i])).cast(),
    );
    crate::global::Loan::to(mplayInfo)
}
pub fn SetPokemonCryVolume(val: u8) {
    crate::gl!(gPokemonCrySong.volumeValue = val & 0x7F);
}
pub fn SetPokemonCryPanpot(val: i8) {
    crate::gl!(gPokemonCrySong.panValue = (val as u8 + C_V) & 0x7F);
}
pub fn SetPokemonCryPitch(val: i16) {
    let b: i16 = val + 0x80;
    let a: u8 = crate::gl!(gPokemonCrySong.tuneValue2) - crate::gl!(gPokemonCrySong.tuneValue);
    crate::gl!(gPokemonCrySong.tieKeyValue = (b >> 8) as u8 & 0x7F);
    crate::gl!(gPokemonCrySong.tuneValue = (b >> 1) as u8 & 0x7F);
    crate::gl!(gPokemonCrySong.tuneValue2 = (a + ((b >> 1) as u8 & 0x7F)) & 0x7F);
}
pub fn SetPokemonCryLength(val: u16) {
    crate::gl!(gPokemonCrySong.length = val);
}
pub fn SetPokemonCryRelease(val: u8) {
    crate::gl!(gPokemonCrySong.releaseValue = val);
}
pub fn SetPokemonCryProgress(val: u32) {
    crate::gl!(gPokemonCrySong.unkCmd0DParam = val);
}
pub fn IsPokemonCryPlaying(mplayInfo: &crate::global::Global<MusicPlayerInfo>) -> u32 {
    let track: crate::global::Loan<'_, MusicPlayerTrack> = crate::gl!(mplayInfo.tracks).cast();
    if !(*track).chan.is_null() && crate::gl!(((*track).chan.r()).track).ptr() == track.ptr() {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn SetPokemonCryChorus(val: i8) {
    if val != 0 {
        crate::gl!(gPokemonCrySong.trackCount = 2);
        crate::gl!(
            gPokemonCrySong.tuneValue2 = (val as u8 + crate::gl!(gPokemonCrySong.tuneValue)) & 0x7F
        );
    } else {
        crate::gl!(gPokemonCrySong.trackCount = 1);
    }
}
#[unsafe(no_mangle)]
pub fn SetPokemonCryStereo(val: u32) {
    let soundInfo: &crate::global::Global<SoundInfo> = crate::m4a_engine::sound_info().seen();
    if val != 0 {
        crate::global::Link::<u16>::io(67108994_).write_volatile(8462);
        crate::gl!(soundInfo.mode &= 254);
    } else {
        crate::global::Link::<u16>::io(67108994_).write_volatile(13058);
        crate::gl!(soundInfo.mode |= 1);
    }
}
pub fn SetPokemonCryPriority(val: u8) {
    crate::gl!(gPokemonCrySong.priority = val);
}
