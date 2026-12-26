//! The MYSTERY EVENT menu: receive an event script over the link cable from
//! another game, run it and save. The script itself runs in
//! mystery_event_script.c.

use crate::agb_main::DoSoftReset;
use crate::agb_main::SetVBlankCallback;
use crate::bg::{
    FillBgTilemapBufferRect_Palette0, InitBgsFromTemplates, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
use crate::ffi::{
    A_BUTTON, B_BUTTON, BgTemplate, COPYWIN_FULL_MODE, CreateTask, DUMMY_WIN_TEMPLATE,
    DrawStdFrameWithCustomTileAndPalette, FONT_NORMAL, MainCallback, PlaySE, SE_SELECT,
    WindowTemplate, gStringVar4, joy_new, main_state, palette_fade_active,
};
use crate::gpu_regs::SetGpuReg;
use crate::link::CheckShouldAdvanceLinkState;
use crate::link::CloseLink;
use crate::link::GetBlockReceivedStatus;
use crate::link::GetLinkPlayerCount_2;
use crate::link::GetLinkPlayerDataExchangeStatusTimed;
use crate::link::IsLinkConnectionEstablished;
use crate::link::IsLinkMaster;
use crate::link::OpenLink;
use crate::link::ResetBlockReceivedFlags;
use crate::link::SetCloseLinkCallback;
use crate::link::Task_DestroySelf;
use crate::link::{gLinkType, gReceivedRemoteLinkPlayers};
use crate::menu::Menu_LoadStdPalAt;
use crate::mystery_event_script::RunMysteryEventScript;
use crate::palette::BeginNormalPaletteFade;
use crate::palette::FillPalette;
use crate::palette::TransferPlttBuffer;
use crate::palette::UpdatePaletteFade;
use crate::save::TrySavingData;
use crate::sound::StopMapMusic;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::StringCopy;
use crate::task::{ResetTasks, RunTasks};
use crate::text::{DeactivateAllTextPrinters, IsTextPrinterActive, RunTextPrinters};
use crate::text_window::LoadUserWindowBorderGfx;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, InitWindows, PutWindowTilemap};

const WIN_MSG: u8 = 0;
const WIN_LOADING: u8 = 1;

const MEVENT_STATUS_LOAD_OK: u32 = 0;
const MEVENT_STATUS_LOAD_ERROR: u32 = 1;
const MEVENT_STATUS_SUCCESS: u32 = 2;
const LINKTYPE_MYSTERY_EVENT: u16 = 0x5501;
const LINK_STAT_MASTER: u32 = 0x20;
const LINK_STAT_PLAYER_COUNT: u32 = 0x1c;
const LINK_STAT_CONN_ESTABLISHED: u32 = 0x40;
const SE_PIN: u16 = 0x15;
const EXCHANGE_DIFF_SELECTIONS: u8 = 3;
const SAVE_NORMAL: u8 = 0;
const LINK_PLAYER_SIZE: usize = 0x1c;
const LINK_PLAYER_LANGUAGE: usize = 0x1a;
const REG_OFFSET_DISPCNT: u8 = 0;
const REG_OFFSET_BLDCNT: u8 = 0x50;
const DISPCNT_MODE0_OBJ1D_BG0: u16 = 0x140;
const PALETTES_ALL: u32 = 0xffff_ffff;
const RGB_BLACK: u16 = 0;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static UNUSED: crate::global::Global<u8> = crate::global::Global::new(0);

static BG_TEMPLATES: [BgTemplate; 1] = [BgTemplate::new(0, 2, 31, 0, 0, 0, 0)];

static WINDOW_TEMPLATES: [WindowTemplate; 3] = [
    WindowTemplate {
        bg: 0,
        tilemapLeft: 4,
        tilemapTop: 15,
        width: 22,
        height: 4,
        paletteNum: 14,
        baseBlock: 20,
    },
    WindowTemplate {
        bg: 0,
        tilemapLeft: 7,
        tilemapTop: 6,
        width: 16,
        height: 4,
        paletteNum: 14,
        baseBlock: 0x6c,
    },
    DUMMY_WIN_TEMPLATE,
];

static TEXT_COLOR: [u8; 3] = [1, 2, 3];

/// `SetMainCallback2` with this module's view of its types.
#[inline]
fn SetMainCallback2(a0: MainCallback) {
    {
        crate::agb_main::SetMainCallback2(Some(a0));
    }
}
/// `AddTextPrinterParameterized4` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized4(
    a0: u8,
    a1: u8,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: crate::global::Rom<u8>,
    a7: i8,
    a8: crate::global::Rom<u8>,
) {
    {
        crate::menu::AddTextPrinterParameterized4(
            a0,
            a1,
            a2,
            a3,
            a4,
            a5,
            a6.link().cast(),
            a7,
            a8.link().cast(),
        );
    }
}

fn vblank_cb() {
    {
        LoadOam()
    };
    {
        ProcessSpriteCopyRequests()
    };
    {
        TransferPlttBuffer()
    };
}

fn language_matches() -> bool {
    let players =
        &raw const (*crate::global::Loan::to(crate::gl!(&@at crate::link::gLinkPlayers;))
            .cast::<u8>());
    let first = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            players.add(LINK_PLAYER_LANGUAGE).cast::<u16>().read()
        }
    };
    let second = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            players
                .add(LINK_PLAYER_SIZE + LINK_PLAYER_LANGUAGE)
                .cast::<u16>()
                .read()
        }
    };
    first == second
}

#[unsafe(no_mangle)]
pub fn CB2_InitMysteryEventMenu() {
    {
        ResetSpriteData()
    };
    {
        FreeAllSpritePalettes()
    };
    ResetTasks();
    {
        SetVBlankCallback(Some(vblank_cb))
    };
    {
        ResetBgsAndClearDma3BusyFlags(0)
    };
    {
        InitBgsFromTemplates(0, crate::global::Rom::of(&BG_TEMPLATES).cast(), 1)
    };
    if { InitWindows(crate::global::Rom::of(&WINDOW_TEMPLATES[0])) } == 0 {
        return;
    }
    {
        DeactivateAllTextPrinters()
    };
    for window in 0..(WINDOW_TEMPLATES.len() - 1) as u8 {
        {
            FillWindowPixelBuffer(window, 0)
        };
    }
    {
        FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 30, 20)
    };
    {
        LoadUserWindowBorderGfx(0, 1, 13 * 16)
    };
    {
        Menu_LoadStdPalAt(14 * 16)
    };
    {
        SetGpuReg(REG_OFFSET_DISPCNT, DISPCNT_MODE0_OBJ1D_BG0)
    };
    {
        SetGpuReg(REG_OFFSET_BLDCNT, 0)
    };
    {
        CreateTask(Task_DestroySelf, 0)
    };
    {
        StopMapMusic()
    };
    RunTasks();
    {
        AnimateSprites()
    };
    {
        BuildOamBuffer()
    };
    {
        RunTextPrinters()
    };
    {
        UpdatePaletteFade()
    };
    {
        FillPalette(RGB_BLACK, 0, 2)
    };
    {
        SetMainCallback2(cb2_mystery_event_menu)
    };
}

/// Copies the message for `status` into `dest` (if it has one) and says
/// whether the load failed.
fn get_event_load_message(dest: crate::global::Loan<'_, u8>, status: u32) -> bool {
    let mut failed = true;
    if status == MEVENT_STATUS_LOAD_OK {
        {
            StringCopy(
                dest,
                crate::global::Rom::of(crate::c::view::<u8, _>(
                    &crate::data::strings::gText_EventSafelyLoaded,
                )),
            )
        };
        failed = false;
    }
    if status == MEVENT_STATUS_SUCCESS {
        failed = false;
    }
    if status == MEVENT_STATUS_LOAD_ERROR {
        {
            StringCopy(
                dest,
                crate::global::Rom::of(crate::c::view::<u8, _>(
                    &crate::data::strings::gText_LoadErrorEndingSession,
                )),
            )
        };
    }
    failed
}

fn print_text(window_id: u8, text: crate::global::Rom<u8>, speed: i8) {
    {
        FillWindowPixelBuffer(window_id, (TEXT_COLOR[0] << 4) | TEXT_COLOR[0])
    };
    {
        AddTextPrinterParameterized4(
            window_id,
            FONT_NORMAL,
            1,
            2,
            0,
            1,
            crate::global::Rom::of(&TEXT_COLOR).cast(),
            speed,
            text,
        )
    };
}

fn fail_with_load_error() -> u8 {
    let buffer = (crate::gl!(&raw gStringVar4)).cast::<u8>();
    {
        get_event_load_message(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(buffer)
            },
            MEVENT_STATUS_LOAD_ERROR,
        )
    };
    {
        print_text(
            WIN_MSG,
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(buffer)
            },
            1,
        )
    };
    13
}

fn cancel() -> u8 {
    {
        PlaySE(SE_SELECT)
    };
    {
        CloseLink()
    };
    15
}

fn cb2_mystery_event_menu() {
    let state = { main_state() };
    let current = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            state.read()
        }
    };
    let link_status = || {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw const (*crate::link::gLinkStatus.as_ptr().cast::<u32>())).read()
        }
    };
    let mut next = current;

    match current {
        0 => {
            {
                DrawStdFrameWithCustomTileAndPalette(WIN_MSG, 1, 1, 0xd)
            };
            {
                PutWindowTilemap(WIN_MSG)
            };
            {
                CopyWindowToVram(WIN_MSG, COPYWIN_FULL_MODE)
            };
            {
                ShowBg(0)
            };
            {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, RGB_BLACK)
            };
            next = 1;
        }
        1 => {
            if !{ palette_fade_active() } {
                {
                    print_text(
                        WIN_MSG,
                        crate::global::Rom::of(crate::c::view::<u8, _>(
                            &crate::data::strings::gText_LinkStandby2,
                        )),
                        1,
                    )
                };
                next = 2;
            }
        }
        2 => {
            if { IsTextPrinterActive(WIN_MSG) } == 0 {
                next = 3;
                {
                    crate::global::Loan::to(&gLinkType).write(LINKTYPE_MYSTERY_EVENT)
                };
                {
                    OpenLink()
                };
            }
        }
        3 => {
            if link_status() & LINK_STAT_MASTER != 0 && link_status() & LINK_STAT_PLAYER_COUNT > 4 {
                {
                    PlaySE(SE_PIN)
                };
                {
                    print_text(
                        WIN_MSG,
                        crate::global::Rom::of(crate::c::view::<u8, _>(
                            &crate::data::strings::gText_PressAToLoadEvent,
                        )),
                        1,
                    )
                };
                next = 4;
            }
            if joy_new(B_BUTTON) {
                next = cancel();
            }
        }
        4 => {
            if { IsTextPrinterActive(WIN_MSG) } == 0 {
                next = 5;
            }
        }
        5 => {
            if { GetLinkPlayerCount_2() } == 2 {
                if joy_new(A_BUTTON) {
                    {
                        PlaySE(SE_SELECT)
                    };
                    {
                        CheckShouldAdvanceLinkState()
                    };
                    {
                        DrawStdFrameWithCustomTileAndPalette(WIN_LOADING, 1, 1, 0xd)
                    };
                    {
                        print_text(
                            WIN_LOADING,
                            crate::global::Rom::of(crate::c::view::<u8, _>(
                                &crate::data::strings::gText_LoadingEvent,
                            )),
                            0,
                        )
                    };
                    {
                        PutWindowTilemap(WIN_LOADING)
                    };
                    {
                        CopyWindowToVram(WIN_LOADING, COPYWIN_FULL_MODE)
                    };
                    next = 6;
                } else if joy_new(B_BUTTON) {
                    next = cancel();
                }
            } else {
                next = fail_with_load_error();
            }
        }
        6 => {
            if { IsLinkConnectionEstablished() } != 0 {
                if { gReceivedRemoteLinkPlayers.get() } != 0 {
                    if { GetLinkPlayerDataExchangeStatusTimed(2, 2) } == EXCHANGE_DIFF_SELECTIONS {
                        {
                            SetCloseLinkCallback()
                        };
                        next = fail_with_load_error();
                    } else if language_matches() {
                        {
                            print_text(
                                WIN_MSG,
                                crate::global::Rom::of(crate::c::view::<u8, _>(
                                    &crate::data::strings::gText_DontRemoveCableTurnOff,
                                )),
                                1,
                            )
                        };
                        next = 7;
                    } else {
                        {
                            CloseLink()
                        };
                        next = fail_with_load_error();
                    }
                }
            } else if joy_new(B_BUTTON) {
                next = cancel();
            }
        }
        7 => {
            if { IsTextPrinterActive(WIN_MSG) } == 0 {
                next = 8;
            }
        }
        8 => {
            if { GetBlockReceivedStatus() } != 0 {
                {
                    ResetBlockReceivedFlags()
                };
                next = 9;
            }
        }
        9 => next = 10,
        10 => {
            {
                SetCloseLinkCallback()
            };
            next = 11;
        }
        11 => {
            if { gReceivedRemoteLinkPlayers.get() } == 0 {
                let buffer =
                    (crate::gl!(&raw @at crate::decompress::gDecompressionBuffer;)).cast::<u8>();
                let status = {
                    RunMysteryEventScript(unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(buffer)
                    })
                } as u16;
                {
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        buffer.write_bytes(0, 0x7d4)
                    }
                };
                if !{
                    get_event_load_message(
                        crate::global::Loan::to(crate::gl!(&gStringVar4)).cast(),
                        u32::from(status),
                    )
                } {
                    {
                        TrySavingData(SAVE_NORMAL)
                    };
                }
                next = 12;
            }
        }
        12 => {
            {
                print_text(
                    WIN_MSG,
                    crate::global::View::of_cell(crate::gl!(&gStringVar4)).cast(),
                    1,
                )
            };
            next = 13;
        }
        13 => {
            if { IsTextPrinterActive(WIN_MSG) } == 0 {
                next = 14;
                {
                    crate::global::Loan::to(crate::gl!(&UNUSED)).write(0)
                };
            }
        }
        14 => {
            if joy_new(A_BUTTON) {
                {
                    PlaySE(SE_SELECT)
                };
                next = 15;
            }
        }
        15 => {
            {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, RGB_BLACK)
            };
            next = 16;
        }
        16 => {
            if !{ palette_fade_active() } {
                {
                    DoSoftReset()
                };
            }
        }
        _ => {}
    }
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            state.write(next)
        }
    };

    if link_status() & LINK_STAT_CONN_ESTABLISHED != 0 && { IsLinkMaster() } == 0 {
        {
            CloseLink()
        };
        let failed = { fail_with_load_error() };
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                state.write(failed)
            }
        };
    }
    RunTasks();
    {
        AnimateSprites()
    };
    {
        BuildOamBuffer()
    };
    {
        RunTextPrinters()
    };
    {
        UpdatePaletteFade()
    };
}
