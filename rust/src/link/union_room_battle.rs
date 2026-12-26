//! The hand-off screen between accepting a Union Room battle and the battle
//! itself: both players confirm, then the chosen two Pokémon are set up.

use crate::agb_main::SetVBlankCallback;
use crate::battle_main::CB2_InitBattle;
use crate::battle_setup::gTrainerBattleOpponent_A;
use crate::bg::{
    FillBgTilemapBufferRect, InitBgsFromTemplates, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
use crate::ffi::{
    BgTemplate, COPYWIN_FULL_MODE, DUMMY_WIN_TEMPLATE, FONT_NORMAL, MainCallback, PARTY_SIZE,
    POKEMON_SIZE, WindowTemplate, main_state,
};
use crate::gpu_regs::SetGpuReg;
use crate::link::GetBlockReceivedStatus;
use crate::link::GetMultiplayerId;
use crate::link::IsLinkTaskFinished;
use crate::link::ResetBlockReceivedFlags;
use crate::link::SetCloseLinkCallback;
use crate::link::SetLinkStandbyCallback;
use crate::link::gReceivedRemoteLinkPlayers;
use crate::malloc::AllocZeroed;
use crate::menu::Menu_LoadStdPal;
use crate::menu::ResetTempTileDataBuffers;
use crate::overworld::CB2_ReturnToField;
use crate::overworld::IncrementGameStat;
use crate::palette::BeginNormalPaletteFade;
use crate::palette::TransferPlttBuffer;
use crate::palette::UpdatePaletteFade;
use crate::pokemon::CalculatePlayerPartyCount;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::task::{ResetTasks, RunTasks};
use crate::text::DeactivateAllTextPrinters;
use crate::text::IsTextPrinterActive;
use crate::text::RunTextPrinters;
use crate::text_window::{DrawTextBorderOuter, LoadUserWindowBorderGfx, LoadUserWindowBorderGfx_};
use crate::union_room::StartUnionRoomBattle;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, InitWindows, PutWindowTilemap,
};

const BATTLE_TYPE_LINK_TRAINER: u16 = 0x0a;
const UNION_ROOM_PARTY_SIZE: usize = 2;
const GAME_STAT_NUM_UNION_ROOM_BATTLES: u8 = 0x32;
const TRAINER_UNION_ROOM: u16 = 0xc00;
const DECLINE: u16 = 0x52;
const ACCEPT: u16 = 0x51;
/// Bytes per player row of `gBlockRecvBuffer`.
const BLOCK_RECV_ROW: usize = 0x100;
const DISPLAY_TILE_WIDTH: u8 = 30;
const DISPLAY_TILE_HEIGHT: u8 = 20;
const PALETTES_ALL: u32 = 0xffff_ffff;
const RGB_BLACK: u16 = 0;

/// `struct UnionRoomBattle { s16 textState; }`
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static BATTLE: crate::global::Global<crate::global::Link<i16>> =
    crate::global::Global::new(crate::global::Link::NULL);

static BG_TEMPLATES: [BgTemplate; 1] = [BgTemplate::new(0, 3, 31, 0, 0, 0, 0)];

static WINDOW_TEMPLATES: [WindowTemplate; 2] = [
    WindowTemplate {
        bg: 0,
        tilemapLeft: 3,
        tilemapTop: 15,
        width: 24,
        height: 4,
        paletteNum: 14,
        baseBlock: 0x014,
    },
    DUMMY_WIN_TEMPLATE,
];

/// White background, dark grey text, light grey shadow.
static TEXT_COLORS: [u8; 3] = [1, 2, 3];

/// `ZeroMonData` with this module's view of its types.
#[inline]
fn ZeroMonData(a0: crate::global::Loan<'_, u8>) {
    {
        crate::pokemon::ZeroMonData(a0.seen());
    }
}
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
fn mon(party: crate::global::Link<u8>, index: usize) -> crate::global::Link<u8> {
    party.at(index * POKEMON_SIZE)
}

fn cb2_set_up_parties_and_start_battle() {
    {
        StartUnionRoomBattle(BATTLE_TYPE_LINK_TRAINER)
    };
    let player = crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gPlayerParty;))
        .cast::<u8>()
        .cast::<u8>();
    let enemy = crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gEnemyParty;))
        .cast::<u8>()
        .cast::<u8>();
    let order =
        crate::global::Loan::to(crate::gl!(&@at crate::party_menu::gSelectedOrderFromParty;))
            .cast::<[u8; 3]>()
            .cast::<u8>();
    for i in 0..UNION_ROOM_PARTY_SIZE {
        let slot = usize::from(order.add(i).read()).wrapping_sub(1);
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                core::ptr::copy(
                    (mon(player, slot)).ptr(),
                    (mon(enemy, i)).ptr(),
                    POKEMON_SIZE,
                )
            }
        };
    }
    for i in 0..PARTY_SIZE {
        {
            ZeroMonData(mon(player, i))
        };
    }
    {
        crate::c::copy(player, enemy, (UNION_ROOM_PARTY_SIZE * POKEMON_SIZE) as u32)
    };
    {
        IncrementGameStat(GAME_STAT_NUM_UNION_ROOM_BATTLES)
    };
    {
        CalculatePlayerPartyCount()
    };
    {
        crate::global::Loan::to(&gTrainerBattleOpponent_A).write(TRAINER_UNION_ROOM)
    };
    {
        SetMainCallback2(CB2_InitBattle)
    };
}

fn print_message(
    mut state: crate::global::Loan<'_, i16>,
    string: crate::global::Rom<u8>,
    speed: i8,
) -> bool {
    match { *state } {
        0 => {
            {
                DrawTextBorderOuter(0, 0x001, 0xd)
            };
            let background = TEXT_COLORS[0];
            {
                FillWindowPixelBuffer(0, (background << 4) | background)
            };
            {
                AddTextPrinterParameterized4(
                    0,
                    FONT_NORMAL,
                    0,
                    1,
                    0,
                    1,
                    crate::global::Rom::of(&TEXT_COLORS).cast(),
                    speed,
                    string,
                )
            };
            {
                PutWindowTilemap(0)
            };
            {
                CopyWindowToVram(0, COPYWIN_FULL_MODE)
            };
            {
                *state = 1
            };
        }
        1 => {
            if { IsTextPrinterActive(0) } == 0 {
                {
                    *state = 0
                };
                return true;
            }
        }
        _ => {}
    }
    false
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

#[inline]
fn received(player: usize) -> u16 {
    let buffer =
        &raw const (*crate::global::Loan::to(crate::gl!(&@at crate::link::gBlockRecvBuffer;))
            .cast::<u8>());
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            buffer.add(player * BLOCK_RECV_ROW).cast::<u16>().read()
        }
    }
}

#[unsafe(no_mangle)]
pub fn CB2_UnionRoomBattle() {
    let state = { main_state() };
    let text_state = { crate::global::Loan::to(crate::gl!(&BATTLE)).read() };
    match {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            state.read()
        }
    } {
        0 => {
            {
                SetGpuReg(0, 0)
            };
            let battle = { AllocZeroed(2) }.cast::<i16>();
            {
                crate::global::Loan::to(crate::gl!(&BATTLE)).write(unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(battle)
                })
            };
            {
                ResetSpriteData()
            };
            {
                FreeAllSpritePalettes()
            };
            ResetTasks();
            {
                ResetBgsAndClearDma3BusyFlags(0)
            };
            InitBgsFromTemplates(0, crate::global::Rom::of(&BG_TEMPLATES).cast(), 1);
            {
                ResetTempTileDataBuffers()
            };
            if { InitWindows(crate::global::Rom::of(&WINDOW_TEMPLATES[0])) } == 0 {
                return;
            }
            {
                DeactivateAllTextPrinters()
            };
            {
                ClearWindowTilemap(0)
            };
            {
                FillWindowPixelBuffer(0, 0x00)
            };
            {
                FillWindowPixelBuffer(0, 0x11)
            };
            {
                FillBgTilemapBufferRect(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT, 0xf)
            };
            {
                LoadUserWindowBorderGfx(0, 1, 13 * 16)
            };
            {
                LoadUserWindowBorderGfx_(0, 1, 13 * 16)
            };
            {
                Menu_LoadStdPal()
            };
            {
                SetVBlankCallback(Some(vblank_cb))
            };
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    state.write(1)
                }
            };
        }
        1 => {
            if {
                print_message(
                    text_state,
                    crate::global::Rom::of(crate::c::view::<u8, _>(
                        &crate::data::strings::gText_CommStandbyAwaitingOtherPlayer,
                    )),
                    0,
                )
            } {
                {
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        state.write(2)
                    }
                };
            }
        }
        2 => {
            {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)
            };
            {
                ShowBg(0)
            };
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    state.write(3)
                }
            };
        }
        3 => {
            if { UpdatePaletteFade() } == 0 {
                let send = crate::global::Loan::to(crate::gl!(&@at crate::link::gBlockSendBuffer;))
                    .cast::<[u8; 0x100]>()
                    .cast::<u8>();
                {
                    send.write_bytes(0, 0x20)
                };
                let order = crate::global::Loan::to(
                    crate::gl!(&@at crate::party_menu::gSelectedOrderFromParty;),
                )
                .cast::<[u8; 3]>()
                .cast::<u8>();
                let first = i32::from(order.read());
                let second = i32::from(order.add(1).read());
                // Only true when no Pokémon were chosen at all.
                let response = if first == -second { DECLINE } else { ACCEPT };
                {
                    send.write(response as u8)
                };
                {
                    SendBlock(0, send.rom(), 0x20)
                };
                {
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        state.write(4)
                    }
                };
            }
        }
        4 => {
            if { GetBlockReceivedStatus() } == 3 {
                if { received(0) } == ACCEPT && { received(1) } == ACCEPT {
                    {
                        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK)
                    };
                    {
                        unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            state.write(50)
                        }
                    };
                } else {
                    {
                        SetCloseLinkCallback()
                    };
                    let me = usize::from(GetMultiplayerId());
                    let next = if { received(me) } == DECLINE { 6 } else { 8 };
                    {
                        unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            state.write(next)
                        }
                    };
                }
                {
                    ResetBlockReceivedFlags()
                };
            }
        }
        50 => {
            if { UpdatePaletteFade() } == 0 {
                {
                    SetLinkStandbyCallback()
                };
                {
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        state.write(51)
                    }
                };
            }
        }
        51 => {
            if { IsLinkTaskFinished() } != 0 {
                {
                    SetMainCallback2(cb2_set_up_parties_and_start_battle)
                };
            }
        }
        6 | 8 => {
            if { gReceivedRemoteLinkPlayers.get() } == 0 {
                let current = {
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        state.read()
                    }
                };
                {
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        state.write(current + 1)
                    }
                };
            }
        }
        7 => {
            if {
                print_message(
                    text_state,
                    crate::global::Rom::of(crate::c::view::<u8, _>(
                        &crate::data::strings::gText_RefusedBattle,
                    )),
                    1,
                )
            } {
                {
                    SetMainCallback2(CB2_ReturnToField)
                };
            }
        }
        9 => {
            if {
                print_message(
                    text_state,
                    crate::global::Rom::of(crate::c::view::<u8, _>(
                        &crate::data::strings::gText_BattleWasRefused,
                    )),
                    1,
                )
            } {
                {
                    SetMainCallback2(CB2_ReturnToField)
                };
            }
        }
        _ => {}
    }
    RunTasks();
    {
        RunTextPrinters()
    };
    {
        AnimateSprites()
    };
    {
        BuildOamBuffer()
    };
    {
        UpdatePaletteFade()
    };
}
