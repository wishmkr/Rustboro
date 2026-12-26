//! Translated from `src/start_menu.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_labels
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetVBlankCallback, gSoftResetDisabled};
use crate::battle_pike::InBattlePike;
use crate::battle_pyramid::{
    CurrentBattlePyramidLocation, PausePyramidChallenge, SoftResetInBattlePyramid,
};
use crate::battle_pyramid_bag::CB2_PyramidBagMenuFromStartMenu;
use crate::bg::{ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagGet, FlagSet};
use crate::event_object_lock::ScriptUnfreezeObjectEvents;
use crate::event_object_movement::FreezeObjectEvents;
use crate::ffi::gSpecialVar_Result;
use crate::field_player_avatar::{PlayerFreeze, StopPlayerAvatar};
use crate::field_screen_effect::ReturnToFieldOpenStartMenu;
use crate::field_specials::InMultiPartnerRoom;
use crate::field_weather::{FadeScreen, PlayRainStoppingSoundEffect};
use crate::fieldmap::SaveMapView;
use crate::frontier_pass::ShowFrontierPass;
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::international_string_util::GetStringRightAlignXOffset;
use crate::item_menu::CB2_BagMenuFromStartMenu;
use crate::link::{Link_AnyPartnersPlayingFRLG_JP, gWirelessCommType};
use crate::load_save::{ClearContinueGameWarpStatus2, SetContinueGameWarpStatusToDynamicWarp};
use crate::menu::{
    AddStartMenuWindow, AddTextPrinterForMessage_2, AddTextPrinterParameterized2,
    BufferSaveMenuText, ClearDialogWindowAndFrame, ClearDialogWindowAndFrameToTransparent,
    ClearStdWindowAndFrame, ClearStdWindowAndFrameToTransparent, DisplayYesNoMenuDefaultYes,
    DisplayYesNoMenuWithDefault, DrawStdWindowFrame, GetStartMenuWindowId, InitMenuNormal,
    LoadMessageBoxAndBorderGfx, LoadMessageBoxAndFrameGfx, Menu_LoadStdPalAt, Menu_MoveCursor,
    Menu_ProcessInputNoWrapClearOnChoose, PrintPlayerNameOnWindow, RemoveStartMenuWindow,
    RunTextPrintersAndIsPrinter0Active,
};
use crate::new_game::gDifferentSaveFile;
use crate::option_menu::CB2_InitOptionMenu;
use crate::overworld::{
    CB2_ReturnToFieldWithOpenMenu, CleanupOverworldWindowsAndTilemaps, IncrementGameStat,
    IsOverworldLinkActive, gFieldCallback2, gLocalLinkPlayerId,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::party_menu::CB2_PartyMenuFromStartMenu;
use crate::pokedex::{CB2_OpenPokedex, GetNationalPokedexCount};
use crate::pokenav::CB2_InitPokeNav;
use crate::safari_zone::{GetSafariZoneFlag, SafariZoneRetirePrompt, gNumSafariBalls};
use crate::save::{
    Task_LinkFullSave, TrySavingData, WriteSaveBlock1Sector, WriteSaveBlock2, gSaveFileStatus,
};
use crate::scanline_effect::{ScanlineEffect_Clear, ScanlineEffect_Stop};
use crate::script::ScriptContext_SetupScript;
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable, UnlockPlayerFieldControls};
use crate::sound::{IsSEPlaying, PlaySE};
use crate::sprite::ResetSpriteData;
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy, StringExpandPlaceholders};
use crate::string_util::{gStringVar1, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks, SwitchTaskToFollowupFunc};
use crate::task::{gTasks, task_set};
use crate::text::IsTextPrinterActive;
use crate::text_window::{DrawTextBorderOuter, LoadUserWindowBorderGfx_};
use crate::trainer_card::{ShowPlayerTrainerCard, ShowTrainerCardInLink};
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::{InUnionRoom, SetUsingUnionRoomStartMenu};
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `SetTaskFuncWithFollowupFunc` with this module's view of its types.
#[inline]
fn SetTaskFuncWithFollowupFunc(a0: u8, a1: Option<fn(u8)>, a2: Option<fn(u8)>) {
    crate::task::SetTaskFuncWithFollowupFunc(
        a0,
        a1.unwrap_or_else(|| crate::c::missing()),
        a2.unwrap_or_else(|| crate::c::missing()),
    );
}
// The C's names for task and sprite data slots.
const tInBattleTower: usize = 2;
// Data tables (translate with cdata.py): sWindowTemplate_SafariBalls sPyramidFloorNames sWindowTemplate_PyramidFloor sWindowTemplate_PyramidPeak sStartMenuItems sBgTemplates_LinkBattleSave sWindowTemplates_LinkBattleSave sSaveInfoWindowTemplate

const MENU_ACTION_BAG: u8 = 2;
const MENU_ACTION_EXIT: u8 = 7;
const MENU_ACTION_OPTION: u8 = 6;
const MENU_ACTION_PLAYER: u8 = 4;
const MENU_ACTION_PLAYER_LINK: u8 = 9;
const MENU_ACTION_POKEDEX: u8 = 0;
const MENU_ACTION_POKEMON: u8 = 1;
const MENU_ACTION_POKENAV: u8 = 3;
const MENU_ACTION_PYRAMID_BAG: u8 = 12;
const MENU_ACTION_REST_FRONTIER: u8 = 10;
const MENU_ACTION_RETIRE_FRONTIER: u8 = 11;
const MENU_ACTION_RETIRE_SAFARI: u8 = 8;
const MENU_ACTION_SAVE: u8 = 5;
const SAVE_CANCELED: u8 = 2;
const SAVE_ERROR: u8 = 3;
const SAVE_IN_PROGRESS: u8 = 0;
const SAVE_SUCCESS: u8 = 1;

static sBgTemplates_LinkBattleSave: Table<CArray<BgTemplate, 1>> =
    Table((&raw const crate::data::start_menu::sBgTemplates_LinkBattleSave).cast());
static sPyramidFloorNames: Table<CArray<crate::global::Link<u8>, 8>> =
    Table((&raw const crate::data::start_menu::sPyramidFloorNames).cast());
static sSaveInfoWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::start_menu::sSaveInfoWindowTemplate).cast());
static sStartMenuItems: Table<CArray<MenuAction, 13>> =
    Table((&raw const crate::data::start_menu::sStartMenuItems).cast());
static sWindowTemplate_PyramidFloor: Table<WindowTemplate> =
    Table((&raw const crate::data::start_menu::sWindowTemplate_PyramidFloor).cast());
static sWindowTemplate_PyramidPeak: Table<WindowTemplate> =
    Table((&raw const crate::data::start_menu::sWindowTemplate_PyramidPeak).cast());
static sWindowTemplate_SafariBalls: Table<WindowTemplate> =
    Table((&raw const crate::data::start_menu::sWindowTemplate_SafariBalls).cast());
static sWindowTemplates_LinkBattleSave: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::start_menu::sWindowTemplates_LinkBattleSave).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMenuCallback: crate::global::Global<Option<fn() -> u8>> =
    crate::global::Global::new(None);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSafariBallsWindowId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattlePyramidFloorWindowId: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sStartMenuCursorPos: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sNumStartMenuActions: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurrentStartMenuActions: crate::global::Global<Aligned<CArray<u8, 9>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sInitStartMenuData: crate::global::Global<Aligned<CArray<i8, 2>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSaveDialogCallback: crate::global::Global<Option<fn() -> u8>> =
    crate::global::Global::new(None);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSaveDialogTimer: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSavingComplete: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSaveInfoWindowId: crate::global::Global<u8> = crate::global::Global::new(0);

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Loan<'_, u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}

pub fn SetDexPokemonPokenavFlags() {
    FlagSet(FLAG_SYS_POKEDEX_GET);
    FlagSet(FLAG_SYS_POKEMON_GET);
    FlagSet(FLAG_SYS_POKENAV_GET);
}
fn BuildStartMenuActions() {
    sNumStartMenuActions.set(0);
    if IsOverworldLinkActive() == TRUE as u32 {
        BuildLinkModeStartMenu();
    } else if InUnionRoom() == TRUE as u32 {
        BuildUnionRoomStartMenu();
    } else if GetSafariZoneFlag() == TRUE as u32 {
        BuildSafariZoneStartMenu();
    } else if InBattlePike() != 0 {
        BuildBattlePikeStartMenu();
    } else if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        BuildBattlePyramidStartMenu();
    } else if InMultiPartnerRoom() != 0 {
        BuildMultiPartnerRoomStartMenu();
    } else {
        BuildNormalStartMenu();
    }
}
fn AddStartMenuAction(action: u8) {
    AppendToList(
        crate::global::Loan::to(crate::gl!(&sCurrentStartMenuActions[0])),
        crate::global::Loan::to(&sNumStartMenuActions),
        action,
    );
}
fn BuildNormalStartMenu() {
    if FlagGet(FLAG_SYS_POKEDEX_GET) == TRUE {
        AddStartMenuAction(MENU_ACTION_POKEDEX);
    }
    if FlagGet(FLAG_SYS_POKEMON_GET) == TRUE {
        AddStartMenuAction(MENU_ACTION_POKEMON);
    }
    AddStartMenuAction(MENU_ACTION_BAG);
    if FlagGet(FLAG_SYS_POKENAV_GET) == TRUE {
        AddStartMenuAction(MENU_ACTION_POKENAV);
    }
    AddStartMenuAction(MENU_ACTION_PLAYER);
    AddStartMenuAction(MENU_ACTION_SAVE);
    AddStartMenuAction(MENU_ACTION_OPTION);
    AddStartMenuAction(MENU_ACTION_EXIT);
}
fn BuildSafariZoneStartMenu() {
    AddStartMenuAction(MENU_ACTION_RETIRE_SAFARI);
    AddStartMenuAction(MENU_ACTION_POKEDEX);
    AddStartMenuAction(MENU_ACTION_POKEMON);
    AddStartMenuAction(MENU_ACTION_BAG);
    AddStartMenuAction(MENU_ACTION_PLAYER);
    AddStartMenuAction(MENU_ACTION_OPTION);
    AddStartMenuAction(MENU_ACTION_EXIT);
}
fn BuildLinkModeStartMenu() {
    AddStartMenuAction(MENU_ACTION_POKEMON);
    AddStartMenuAction(MENU_ACTION_BAG);
    if FlagGet(FLAG_SYS_POKENAV_GET) == TRUE {
        AddStartMenuAction(MENU_ACTION_POKENAV);
    }
    AddStartMenuAction(MENU_ACTION_PLAYER_LINK);
    AddStartMenuAction(MENU_ACTION_OPTION);
    AddStartMenuAction(MENU_ACTION_EXIT);
}
fn BuildUnionRoomStartMenu() {
    AddStartMenuAction(MENU_ACTION_POKEMON);
    AddStartMenuAction(MENU_ACTION_BAG);
    if FlagGet(FLAG_SYS_POKENAV_GET) == TRUE {
        AddStartMenuAction(MENU_ACTION_POKENAV);
    }
    AddStartMenuAction(MENU_ACTION_PLAYER);
    AddStartMenuAction(MENU_ACTION_OPTION);
    AddStartMenuAction(MENU_ACTION_EXIT);
}
fn BuildBattlePikeStartMenu() {
    AddStartMenuAction(MENU_ACTION_POKEDEX);
    AddStartMenuAction(MENU_ACTION_POKEMON);
    AddStartMenuAction(MENU_ACTION_PLAYER);
    AddStartMenuAction(MENU_ACTION_OPTION);
    AddStartMenuAction(MENU_ACTION_EXIT);
}
fn BuildBattlePyramidStartMenu() {
    AddStartMenuAction(MENU_ACTION_POKEMON);
    AddStartMenuAction(MENU_ACTION_PYRAMID_BAG);
    AddStartMenuAction(MENU_ACTION_PLAYER);
    AddStartMenuAction(MENU_ACTION_REST_FRONTIER);
    AddStartMenuAction(MENU_ACTION_RETIRE_FRONTIER);
    AddStartMenuAction(MENU_ACTION_OPTION);
    AddStartMenuAction(MENU_ACTION_EXIT);
}
fn BuildMultiPartnerRoomStartMenu() {
    AddStartMenuAction(MENU_ACTION_POKEMON);
    AddStartMenuAction(MENU_ACTION_PLAYER);
    AddStartMenuAction(MENU_ACTION_OPTION);
    AddStartMenuAction(MENU_ACTION_EXIT);
}
fn ShowSafariBallsWindow() {
    sSafariBallsWindowId.set(AddWindow(&*sWindowTemplate_SafariBalls) as u8);
    PutWindowTilemap(sSafariBallsWindowId.get());
    DrawStdWindowFrame(sSafariBallsWindowId.get(), FALSE);
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        gNumSafariBalls.get() as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_SafariBallStock),
    );
    AddTextPrinterParameterized(
        sSafariBallsWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(sSafariBallsWindowId.get(), COPYWIN_GFX);
}
fn ShowPyramidFloorWindow() {
    if crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
        == FRONTIER_STAGES_PER_CHALLENGE
    {
        sBattlePyramidFloorWindowId.set(AddWindow(&*sWindowTemplate_PyramidPeak) as u8);
    } else {
        sBattlePyramidFloorWindowId.set(AddWindow(&*sWindowTemplate_PyramidFloor) as u8);
    }
    PutWindowTilemap(sBattlePyramidFloorWindowId.get());
    DrawStdWindowFrame(sBattlePyramidFloorWindowId.get(), FALSE);
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        sPyramidFloorNames
            [crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)]
        .rom(),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_BattlePyramidFloor),
    );
    AddTextPrinterParameterized(
        sBattlePyramidFloorWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(sBattlePyramidFloorWindowId.get(), COPYWIN_GFX);
}
fn RemoveExtraStartMenuWindows() {
    if GetSafariZoneFlag() != 0 {
        ClearStdWindowAndFrameToTransparent(sSafariBallsWindowId.get(), FALSE);
        CopyWindowToVram(sSafariBallsWindowId.get(), COPYWIN_GFX);
        RemoveWindow(sSafariBallsWindowId.get());
    }
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        ClearStdWindowAndFrameToTransparent(sBattlePyramidFloorWindowId.get(), FALSE);
        RemoveWindow(sBattlePyramidFloorWindowId.get());
    }
}
fn PrintStartMenuActions(mut pIndex: crate::global::Loan<'_, i8>, mut count: u32) -> u32 {
    let mut index: i8 = *pIndex;
    loop {
        if unsafe {
            /* SAFETY: the game is the only user, as in C. */
            sStartMenuItems[crate::gl!(sCurrentStartMenuActions[index])]
                .func
                .u8_void
        } == Some(StartMenuPlayerNameCallback as fn() -> u8)
        {
            PrintPlayerNameOnWindow(
                GetStartMenuWindowId(),
                sStartMenuItems[crate::gl!(sCurrentStartMenuActions[index])].text,
                8,
                ((index as u16) << 4) + 9,
            );
        } else {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                sStartMenuItems[crate::gl!(sCurrentStartMenuActions[index])]
                    .text
                    .rom(),
            );
            AddTextPrinterParameterized(
                GetStartMenuWindowId(),
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                8,
                ((index as u8) << 4) + 9,
                TEXT_SKIP_DRAW,
                None,
            );
        }
        index += 1;
        if index as i32 >= sNumStartMenuActions.get() as i32 {
            *pIndex = index;
            return TRUE as u32;
        }
        count -= 1;
        if count == 0 {
            break;
        }
    }
    *pIndex = index;
    FALSE as u32
}
fn InitStartMenuStep() -> u32 {
    let state: i8 = crate::gl!(sInitStartMenuData[0]);
    match state {
        0 => {
            crate::gl!(sInitStartMenuData[0] += 1);
        }
        1 => {
            BuildStartMenuActions();
            crate::gl!(sInitStartMenuData[0] += 1);
        }
        2 => {
            LoadMessageBoxAndBorderGfx();
            DrawStdWindowFrame(AddStartMenuWindow(sNumStartMenuActions.get()), FALSE);
            crate::gl!(sInitStartMenuData[1] = 0);
            crate::gl!(sInitStartMenuData[0] += 1);
        }
        3 => {
            if GetSafariZoneFlag() != 0 {
                ShowSafariBallsWindow();
            }
            if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
                ShowPyramidFloorWindow();
            }
            crate::gl!(sInitStartMenuData[0] += 1);
        }
        4 => {
            if PrintStartMenuActions(
                crate::global::Loan::to(crate::gl!(&sInitStartMenuData[1])),
                2,
            ) != 0
            {
                crate::gl!(sInitStartMenuData[0] += 1);
            }
        }
        5 => {
            sStartMenuCursorPos.set(InitMenuNormal(
                GetStartMenuWindowId(),
                FONT_NORMAL,
                0,
                9,
                16,
                sNumStartMenuActions.get(),
                sStartMenuCursorPos.get(),
            ));
            CopyWindowToVram(GetStartMenuWindowId(), COPYWIN_MAP);
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn InitStartMenu() {
    crate::gl!(sInitStartMenuData[0] = 0);
    crate::gl!(sInitStartMenuData[1] = 0);
    while InitStartMenuStep() == 0 {}
}
pub(crate) fn StartMenuTask(taskId: u8) {
    if InitStartMenuStep() == TRUE as u32 {
        SwitchTaskToFollowupFunc(taskId);
    }
}
fn CreateStartMenuTask(followupFunc: Option<fn(u8)>) {
    crate::gl!(sInitStartMenuData[0] = 0);
    crate::gl!(sInitStartMenuData[1] = 0);
    let taskId: u8 = CreateTask(Some(StartMenuTask), 0x50);
    SetTaskFuncWithFollowupFunc(taskId, Some(StartMenuTask), followupFunc);
}
pub(crate) fn FieldCB_ReturnToFieldStartMenu() -> u8 {
    if InitStartMenuStep() == FALSE as u32 {
        return FALSE;
    }
    ReturnToFieldOpenStartMenu();
    TRUE
}
pub fn ShowReturnToFieldStartMenu() {
    crate::gl!(sInitStartMenuData[0] = 0);
    crate::gl!(sInitStartMenuData[1] = 0);
    crate::gl!(gFieldCallback2 = Some(FieldCB_ReturnToFieldStartMenu));
}
pub fn Task_ShowStartMenu(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if InUnionRoom() == TRUE as u32 {
                SetUsingUnionRoomStartMenu();
            }
            crate::gl!(gMenuCallback = Some(HandleStartMenuInput));
            crate::gl!(task.data[0] += 1);
        }
        1 if gMenuCallback.get().unwrap_or_else(|| crate::c::missing())() == TRUE => {
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub fn ShowStartMenu() {
    if IsOverworldLinkActive() == 0 {
        FreezeObjectEvents();
        PlayerFreeze();
        StopPlayerAvatar();
    }
    CreateStartMenuTask(Some(Task_ShowStartMenu));
    LockPlayerFieldControls();
}
pub(crate) fn HandleStartMenuInput() -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
        PlaySE(SE_SELECT);
        sStartMenuCursorPos.set(Menu_MoveCursor(-1));
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
        PlaySE(SE_SELECT);
        sStartMenuCursorPos.set(Menu_MoveCursor(1));
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        if unsafe {
            /* SAFETY: the game is the only user, as in C. */
            sStartMenuItems[{
                let gl_i0 = sStartMenuCursorPos.get();
                crate::gl!(sCurrentStartMenuActions[gl_i0])
            }]
            .func
            .u8_void
        } == Some(StartMenuPokedexCallback as fn() -> u8)
            && GetNationalPokedexCount(FLAG_GET_SEEN) == 0
        {
            return FALSE;
        }
        crate::gl!(
            gMenuCallback = unsafe {
                /* SAFETY: the game is the only user, as in C. */
                sStartMenuItems[{
                    let gl_i1 = sStartMenuCursorPos.get();
                    crate::gl!(sCurrentStartMenuActions[gl_i1])
                }]
                .func
                .u8_void
            }
        );
        if crate::gl!(gMenuCallback) != Some(StartMenuSaveCallback as fn() -> u8)
            && crate::gl!(gMenuCallback) != Some(StartMenuExitCallback as fn() -> u8)
            && crate::gl!(gMenuCallback) != Some(StartMenuSafariZoneRetireCallback as fn() -> u8)
            && crate::gl!(gMenuCallback) != Some(StartMenuBattlePyramidRetireCallback as fn() -> u8)
        {
            FadeScreen(FADE_TO_BLACK, 0);
        }
        return FALSE;
    }
    if crate::gl!(gMain.newKeys) as i32 & 10 != 0 {
        RemoveExtraStartMenuWindows();
        HideStartMenu();
        return TRUE;
    }
    FALSE
}
pub(crate) fn StartMenuPokedexCallback() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        IncrementGameStat(GAME_STAT_CHECKED_POKEDEX);
        PlayRainStoppingSoundEffect();
        RemoveExtraStartMenuWindows();
        CleanupOverworldWindowsAndTilemaps();
        SetMainCallback2(Some(CB2_OpenPokedex));
        return TRUE;
    }
    FALSE
}
pub(crate) fn StartMenuPokemonCallback() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        PlayRainStoppingSoundEffect();
        RemoveExtraStartMenuWindows();
        CleanupOverworldWindowsAndTilemaps();
        SetMainCallback2(Some(CB2_PartyMenuFromStartMenu));
        return TRUE;
    }
    FALSE
}
pub(crate) fn StartMenuBagCallback() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        PlayRainStoppingSoundEffect();
        RemoveExtraStartMenuWindows();
        CleanupOverworldWindowsAndTilemaps();
        SetMainCallback2(Some(CB2_BagMenuFromStartMenu));
        return TRUE;
    }
    FALSE
}
pub(crate) fn StartMenuPokeNavCallback() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        PlayRainStoppingSoundEffect();
        RemoveExtraStartMenuWindows();
        CleanupOverworldWindowsAndTilemaps();
        SetMainCallback2(Some(CB2_InitPokeNav));
        return TRUE;
    }
    FALSE
}
pub(crate) fn StartMenuPlayerNameCallback() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        PlayRainStoppingSoundEffect();
        RemoveExtraStartMenuWindows();
        CleanupOverworldWindowsAndTilemaps();
        if IsOverworldLinkActive() != 0 || InUnionRoom() != 0 {
            ShowPlayerTrainerCard(Some(CB2_ReturnToFieldWithOpenMenu));
        } else if FlagGet(FLAG_SYS_FRONTIER_PASS) != 0 {
            ShowFrontierPass(Some(CB2_ReturnToFieldWithOpenMenu));
        } else {
            ShowPlayerTrainerCard(Some(CB2_ReturnToFieldWithOpenMenu));
        }
        return TRUE;
    }
    FALSE
}
pub(crate) fn StartMenuSaveCallback() -> u8 {
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        RemoveExtraStartMenuWindows();
    }
    crate::gl!(gMenuCallback = Some(SaveStartCallback));
    FALSE
}
pub(crate) fn StartMenuOptionCallback() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        PlayRainStoppingSoundEffect();
        RemoveExtraStartMenuWindows();
        CleanupOverworldWindowsAndTilemaps();
        SetMainCallback2(Some(CB2_InitOptionMenu));
        crate::gl!(gMain.savedCallback = Some(CB2_ReturnToFieldWithOpenMenu));
        return TRUE;
    }
    FALSE
}
pub(crate) fn StartMenuExitCallback() -> u8 {
    RemoveExtraStartMenuWindows();
    HideStartMenu();
    TRUE
}
pub(crate) fn StartMenuSafariZoneRetireCallback() -> u8 {
    RemoveExtraStartMenuWindows();
    HideStartMenu();
    SafariZoneRetirePrompt();
    TRUE
}
pub(crate) fn StartMenuLinkModePlayerNameCallback() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        PlayRainStoppingSoundEffect();
        CleanupOverworldWindowsAndTilemaps();
        ShowTrainerCardInLink(
            gLocalLinkPlayerId.get(),
            Some(CB2_ReturnToFieldWithOpenMenu),
        );
        return TRUE;
    }
    FALSE
}
pub(crate) fn StartMenuBattlePyramidRetireCallback() -> u8 {
    crate::gl!(gMenuCallback = Some(BattlePyramidRetireStartCallback));
    FALSE
}
pub fn ShowBattlePyramidStartMenu() {
    ClearDialogWindowAndFrameToTransparent(0, 0);
    ScriptUnfreezeObjectEvents();
    CreateStartMenuTask(Some(Task_ShowStartMenu));
    LockPlayerFieldControls();
}
pub(crate) fn StartMenuBattlePyramidBagCallback() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        PlayRainStoppingSoundEffect();
        RemoveExtraStartMenuWindows();
        CleanupOverworldWindowsAndTilemaps();
        SetMainCallback2(Some(CB2_PyramidBagMenuFromStartMenu));
        return TRUE;
    }
    FALSE
}
pub(crate) fn SaveStartCallback() -> u8 {
    InitSave();
    crate::gl!(gMenuCallback = Some(SaveCallback));
    FALSE
}
pub(crate) fn SaveCallback() -> u8 {
    match RunSaveCallback() {
        SAVE_IN_PROGRESS => {
            return FALSE;
        }
        SAVE_CANCELED => {
            ClearDialogWindowAndFrameToTransparent(0, 0);
            InitStartMenu();
            crate::gl!(gMenuCallback = Some(HandleStartMenuInput));
            return FALSE;
        }
        SAVE_SUCCESS | SAVE_ERROR => {
            ClearDialogWindowAndFrameToTransparent(0, TRUE);
            ScriptUnfreezeObjectEvents();
            UnlockPlayerFieldControls();
            SoftResetInBattlePyramid();
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
pub(crate) fn BattlePyramidRetireStartCallback() -> u8 {
    InitBattlePyramidRetire();
    crate::gl!(gMenuCallback = Some(BattlePyramidRetireCallback));
    FALSE
}
pub(crate) fn BattlePyramidRetireReturnCallback() -> u8 {
    InitStartMenu();
    crate::gl!(gMenuCallback = Some(HandleStartMenuInput));
    FALSE
}
pub(crate) fn BattlePyramidRetireCallback() -> u8 {
    match RunSaveCallback() {
        SAVE_SUCCESS => {
            RemoveExtraStartMenuWindows();
            crate::gl!(gMenuCallback = Some(BattlePyramidRetireReturnCallback));
            return FALSE;
        }
        SAVE_IN_PROGRESS => {
            return FALSE;
        }
        SAVE_CANCELED => {
            ClearDialogWindowAndFrameToTransparent(0, TRUE);
            ScriptUnfreezeObjectEvents();
            UnlockPlayerFieldControls();
            ScriptContext_SetupScript(crate::label!(BattlePyramid_Retire));
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
fn InitSave() {
    SaveMapView();
    crate::gl!(sSaveDialogCallback = Some(SaveConfirmSaveCallback));
    sSavingComplete.set(FALSE);
}
fn RunSaveCallback() -> u8 {
    if RunTextPrintersAndIsPrinter0Active() == TRUE as u16 {
        return SAVE_IN_PROGRESS;
    }
    sSavingComplete.set(FALSE);
    sSaveDialogCallback
        .get()
        .unwrap_or_else(|| crate::c::missing())()
}
#[unsafe(no_mangle)]
pub fn SaveGame() {
    InitSave();
    CreateTask(Some(SaveGameTask), 0x50);
}
fn ShowSaveMessage(message: crate::global::Loan<'_, u8>, saveCallback: Option<fn() -> u8>) {
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        message.rom(),
    );
    LoadMessageBoxAndFrameGfx(0, TRUE);
    AddTextPrinterForMessage_2(TRUE);
    sSavingComplete.set(TRUE);
    crate::gl!(sSaveDialogCallback = saveCallback);
}
pub(crate) fn SaveGameTask(taskId: u8) {
    let status: u8 = RunSaveCallback();
    match status {
        SAVE_CANCELED | SAVE_ERROR => {
            gSpecialVar_Result.set(0);
        }
        SAVE_SUCCESS => {
            gSpecialVar_Result.set(status as u16);
        }
        SAVE_IN_PROGRESS => {
            return;
        }
        _ => {}
    }
    DestroyTask(taskId);
    ScriptContext_Enable();
}
fn HideSaveMessageWindow() {
    ClearDialogWindowAndFrame(0, TRUE);
}
fn HideSaveInfoWindow() {
    RemoveSaveInfoWindow();
}
fn SaveStartTimer() {
    sSaveDialogTimer.set(60);
}
fn SaveSuccesTimer() -> u8 {
    sSaveDialogTimer.set(sSaveDialogTimer.get() - (1));
    if crate::gl!(gMain.heldKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        return TRUE;
    }
    if sSaveDialogTimer.get() == 0 {
        return TRUE;
    }
    FALSE
}
fn SaveErrorTimer() -> u8 {
    if sSaveDialogTimer.get() != 0 {
        sSaveDialogTimer.set(sSaveDialogTimer.get() - (1));
    } else if crate::gl!(gMain.heldKeys) as i32 & A_BUTTON != 0 {
        return TRUE;
    }
    FALSE
}
pub(crate) fn SaveConfirmSaveCallback() -> u8 {
    ClearStdWindowAndFrame(GetStartMenuWindowId(), FALSE);
    RemoveStartMenuWindow();
    ShowSaveInfoWindow();
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        ShowSaveMessage(
            crate::label!(gText_BattlePyramidConfirmRest).link(),
            Some(SaveYesNoCallback),
        );
    } else {
        ShowSaveMessage(
            crate::label!(gText_ConfirmSave).link(),
            Some(SaveYesNoCallback),
        );
    }
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveYesNoCallback() -> u8 {
    DisplayYesNoMenuDefaultYes();
    crate::gl!(sSaveDialogCallback = Some(SaveConfirmInputCallback));
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveConfirmInputCallback() -> u8 {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let fall = false;
        if sw1 == 0 {
            match gSaveFileStatus.get() {
                0 | SAVE_STATUS_CORRUPT => {
                    if gDifferentSaveFile.get() == FALSE {
                        crate::gl!(sSaveDialogCallback = Some(SaveFileExistsCallback));
                        return SAVE_IN_PROGRESS;
                    }
                    crate::gl!(sSaveDialogCallback = Some(SaveSavingMessageCallback));
                    return SAVE_IN_PROGRESS;
                }
                _ => {
                    crate::gl!(sSaveDialogCallback = Some(SaveFileExistsCallback));
                    return SAVE_IN_PROGRESS;
                }
            }
        }
        if fall || sw1 == MENU_B_PRESSED || sw1 == 1 {
            HideSaveInfoWindow();
            HideSaveMessageWindow();
            return SAVE_CANCELED;
        }
    }
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveFileExistsCallback() -> u8 {
    if gDifferentSaveFile.get() == TRUE {
        ShowSaveMessage(
            crate::label!(gText_DifferentSaveFile).link(),
            Some(SaveConfirmOverwriteDefaultNoCallback),
        );
    } else {
        ShowSaveMessage(
            crate::label!(gText_AlreadySavedFile).link(),
            Some(SaveConfirmOverwriteCallback),
        );
    }
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveConfirmOverwriteDefaultNoCallback() -> u8 {
    DisplayYesNoMenuWithDefault(1);
    crate::gl!(sSaveDialogCallback = Some(SaveOverwriteInputCallback));
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveConfirmOverwriteCallback() -> u8 {
    DisplayYesNoMenuDefaultYes();
    crate::gl!(sSaveDialogCallback = Some(SaveOverwriteInputCallback));
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveOverwriteInputCallback() -> u8 {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        0 => {
            crate::gl!(sSaveDialogCallback = Some(SaveSavingMessageCallback));
            return SAVE_IN_PROGRESS;
        }
        MENU_B_PRESSED | 1 => {
            HideSaveInfoWindow();
            HideSaveMessageWindow();
            return SAVE_CANCELED;
        }
        _ => {}
    }
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveSavingMessageCallback() -> u8 {
    ShowSaveMessage(
        crate::label!(gText_SavingDontTurnOff).link(),
        Some(SaveDoSaveCallback),
    );
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveDoSaveCallback() -> u8 {
    let mut saveStatus: u8 = 0;
    IncrementGameStat(GAME_STAT_SAVED_GAME);
    PausePyramidChallenge();
    if gDifferentSaveFile.get() == TRUE {
        saveStatus = TrySavingData(SAVE_OVERWRITE_DIFFERENT_FILE);
        gDifferentSaveFile.set(FALSE);
    } else {
        saveStatus = TrySavingData(SAVE_NORMAL);
    }
    if saveStatus == SAVE_STATUS_OK {
        ShowSaveMessage(
            crate::label!(gText_PlayerSavedGame).link(),
            Some(SaveSuccessCallback),
        );
    } else {
        ShowSaveMessage(
            crate::label!(gText_SaveError).link(),
            Some(SaveErrorCallback),
        );
    }
    SaveStartTimer();
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveSuccessCallback() -> u8 {
    if IsTextPrinterActive(0) == 0 {
        PlaySE(SE_SAVE);
        crate::gl!(sSaveDialogCallback = Some(SaveReturnSuccessCallback));
    }
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveReturnSuccessCallback() -> u8 {
    if IsSEPlaying() == 0 && SaveSuccesTimer() != 0 {
        HideSaveInfoWindow();
        return SAVE_SUCCESS;
    } else {
        return SAVE_IN_PROGRESS;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn SaveErrorCallback() -> u8 {
    if IsTextPrinterActive(0) == 0 {
        PlaySE(SE_BOO);
        crate::gl!(sSaveDialogCallback = Some(SaveReturnErrorCallback));
    }
    SAVE_IN_PROGRESS
}
pub(crate) fn SaveReturnErrorCallback() -> u8 {
    if SaveErrorTimer() == 0 {
        return SAVE_IN_PROGRESS;
    } else {
        HideSaveInfoWindow();
        return SAVE_ERROR;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn InitBattlePyramidRetire() {
    crate::gl!(sSaveDialogCallback = Some(BattlePyramidConfirmRetireCallback));
    sSavingComplete.set(FALSE);
}
pub(crate) fn BattlePyramidConfirmRetireCallback() -> u8 {
    ClearStdWindowAndFrame(GetStartMenuWindowId(), FALSE);
    RemoveStartMenuWindow();
    ShowSaveMessage(
        crate::label!(gText_BattlePyramidConfirmRetire).link(),
        Some(BattlePyramidRetireYesNoCallback),
    );
    SAVE_IN_PROGRESS
}
pub(crate) fn BattlePyramidRetireYesNoCallback() -> u8 {
    DisplayYesNoMenuWithDefault(1);
    crate::gl!(sSaveDialogCallback = Some(BattlePyramidRetireInputCallback));
    SAVE_IN_PROGRESS
}
pub(crate) fn BattlePyramidRetireInputCallback() -> u8 {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        0 => {
            return SAVE_CANCELED;
        }
        MENU_B_PRESSED | 1 => {
            HideSaveMessageWindow();
            return SAVE_SUCCESS;
        }
        _ => {}
    }
    SAVE_IN_PROGRESS
}
pub(crate) fn VBlankCB_LinkBattleSave() {
    TransferPlttBuffer();
}
fn InitSaveWindowAfterLinkBattle(mut state: crate::global::Loan<'_, u8>) -> u32 {
    match *state {
        0 => {
            SetGpuReg(0x0, 0x0000);
            SetVBlankCallback(None);
            ScanlineEffect_Stop();
            {
                {
                    let mut _dest: crate::global::Loan<'_, u16> =
                        crate::global::Link::<u16>::video(PLTT as usize);
                    let mut _size: u32 = PLTT_SIZE;
                    {
                        {
                            let mut tmp: u16 = 0;
                            crate::store!(tmp, 0);
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                                    (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                    }
                }
            }
            {
                let mut _dest: crate::global::Loan<'_, u8> =
                    { crate::global::Link::<u8>::vram(VRAM as usize).cast() };
                let mut _size: u32 = VRAM_SIZE;
                loop {
                    {
                        {
                            let mut tmp: u16 = 0;
                            crate::store!(tmp, 0);
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    dmaRegs.at(2).write_volatile(0x81000800);
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                    }
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                    if _size <= 0x1000 {
                        {
                            {
                                let mut tmp: u16 = 0;
                                crate::store!(tmp, 0);
                                {
                                    {
                                        let dmaRegs: crate::global::Loan<'_, u32> =
                                            crate::global::Link::<u32>::io(67109076_);
                                        dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                        (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                        (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                        let _ = (dmaRegs.at(2)).read_volatile();
                                    }
                                }
                            }
                        }
                        break;
                    }
                }
            }
        }
        1 => {
            ResetSpriteData();
            ResetTasks();
            ResetPaletteFade();
            ScanlineEffect_Clear();
        }
        2 => {
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(
                0,
                crate::global::Link::first(&sBgTemplates_LinkBattleSave),
                1,
            );
            InitWindows(crate::global::Rom::of(&sWindowTemplates_LinkBattleSave[0]));
            LoadUserWindowBorderGfx_(0, 8, 224);
            Menu_LoadStdPalAt(240);
        }
        3 => {
            ShowBg(0);
            BlendPalettes(PALETTES_ALL, 16, 0);
            SetVBlankCallback(Some(VBlankCB_LinkBattleSave));
            EnableInterrupts(1);
        }
        4 => {
            return TRUE as u32;
        }
        _ => {}
    }
    *state += 1;
    FALSE as u32
}
pub fn CB2_SetUpSaveAfterLinkBattle() {
    if InitSaveWindowAfterLinkBattle(crate::global::Loan::to(crate::gl!(&gMain.state))) != 0 {
        CreateTask(Some(Task_SaveAfterLinkBattle), 0x50);
        SetMainCallback2(Some(CB2_SaveAfterLinkBattle));
    }
}
pub(crate) fn CB2_SaveAfterLinkBattle() {
    RunTasks();
    UpdatePaletteFade();
}
pub(crate) fn Task_SaveAfterLinkBattle(taskId: u8) {
    let mut state: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        match *state {
            0 => {
                FillWindowPixelBuffer(0, 17);
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    crate::label!(gText_SavingDontTurnOffPower).link(),
                    TEXT_SKIP_DRAW,
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
                DrawTextBorderOuter(0, 8, 14);
                PutWindowTilemap(0);
                CopyWindowToVram(0, COPYWIN_FULL);
                BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
                if gWirelessCommType.get() != 0 && InUnionRoom() != 0 {
                    if Link_AnyPartnersPlayingFRLG_JP() != 0 {
                        *state = 1;
                    } else {
                        *state = 5;
                    }
                } else {
                    gSoftResetDisabled.set(TRUE);
                    *state = 1;
                }
            }
            1 => {
                SetContinueGameWarpStatusToDynamicWarp();
                WriteSaveBlock2();
                *state = 2;
            }
            2 => {
                if WriteSaveBlock1Sector() != 0 {
                    ClearContinueGameWarpStatus2();
                    *state = 3;
                    gSoftResetDisabled.set(FALSE);
                }
            }
            3 => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
                *state = 4;
            }
            4 => {
                FreeAllWindowBuffers();
                SetMainCallback2(crate::gl!(gMain.savedCallback));
                DestroyTask(taskId);
            }
            5 => {
                CreateTask(Some(Task_LinkFullSave), 5);
                *state = 6;
            }
            6 if FuncIsActiveTask(Some(Task_LinkFullSave)) == 0 => {
                *state = 3;
            }
            _ => {}
        }
    }
}
fn ShowSaveInfoWindow() {
    let mut saveInfoWindow: WindowTemplate = *sSaveInfoWindowTemplate;
    if FlagGet(FLAG_SYS_POKEDEX_GET) == 0 {
        saveInfoWindow.height -= 2;
    }
    sSaveInfoWindowId.set(AddWindow(&saveInfoWindow) as u8);
    DrawStdWindowFrame(sSaveInfoWindowId.get(), FALSE);
    let gender: u8 = crate::gl!((crate::save_blocks::save2()).playerGender);
    let mut color: u8 = TEXT_COLOR_RED;
    if gender == MALE {
        color = TEXT_COLOR_BLUE;
    }
    let mut yOffset: u32 = 1;
    BufferSaveMenuText(
        SAVE_MENU_LOCATION,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        TEXT_COLOR_GREEN,
    );
    AddTextPrinterParameterized(
        sSaveInfoWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        yOffset as u8,
        TEXT_SKIP_DRAW,
        None,
    );
    yOffset += 16;
    AddTextPrinterParameterized(
        sSaveInfoWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_SavingPlayer),
        0,
        yOffset as u8,
        TEXT_SKIP_DRAW,
        None,
    );
    BufferSaveMenuText(
        SAVE_MENU_NAME,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        color,
    );
    let mut xOffset: u32 = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        0x70,
    ) as u32;
    PrintPlayerNameOnWindow(
        sSaveInfoWindowId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        xOffset as u16,
        yOffset as u16,
    );
    yOffset += 16;
    AddTextPrinterParameterized(
        sSaveInfoWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_SavingBadges),
        0,
        yOffset as u8,
        TEXT_SKIP_DRAW,
        None,
    );
    BufferSaveMenuText(
        SAVE_MENU_BADGES,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        color,
    );
    xOffset = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        0x70,
    ) as u32;
    AddTextPrinterParameterized(
        sSaveInfoWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        xOffset as u8,
        yOffset as u8,
        TEXT_SKIP_DRAW,
        None,
    );
    if FlagGet(FLAG_SYS_POKEDEX_GET) == TRUE {
        yOffset += 16;
        AddTextPrinterParameterized(
            sSaveInfoWindowId.get(),
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_SavingPokedex),
            0,
            yOffset as u8,
            TEXT_SKIP_DRAW,
            None,
        );
        BufferSaveMenuText(
            SAVE_MENU_CAUGHT,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            color,
        );
        xOffset = GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
            0x70,
        ) as u32;
        AddTextPrinterParameterized(
            sSaveInfoWindowId.get(),
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            xOffset as u8,
            yOffset as u8,
            TEXT_SKIP_DRAW,
            None,
        );
    }
    yOffset += 16;
    AddTextPrinterParameterized(
        sSaveInfoWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_SavingTime),
        0,
        yOffset as u8,
        TEXT_SKIP_DRAW,
        None,
    );
    BufferSaveMenuText(
        SAVE_MENU_PLAY_TIME,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        color,
    );
    xOffset = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        0x70,
    ) as u32;
    AddTextPrinterParameterized(
        sSaveInfoWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        xOffset as u8,
        yOffset as u8,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(sSaveInfoWindowId.get(), COPYWIN_GFX);
}
fn RemoveSaveInfoWindow() {
    ClearStdWindowAndFrame(sSaveInfoWindowId.get(), FALSE);
    RemoveWindow(sSaveInfoWindowId.get());
}
pub(crate) fn Task_WaitForBattleTowerLinkSave(taskId: u8) {
    if FuncIsActiveTask(Some(Task_LinkFullSave)) == 0 {
        DestroyTask(taskId);
        ScriptContext_Enable();
    }
}
#[unsafe(no_mangle)]
pub fn SaveForBattleTowerLink() {
    let taskId: u8 = CreateTask(Some(Task_LinkFullSave), 5);
    task_set(taskId, tInBattleTower, TRUE as i16);
    task_set(
        CreateTask(Some(Task_WaitForBattleTowerLinkSave), 6),
        1,
        taskId as i16,
    );
}
fn HideStartMenuWindow() {
    ClearStdWindowAndFrame(GetStartMenuWindowId(), TRUE);
    RemoveStartMenuWindow();
    ScriptUnfreezeObjectEvents();
    UnlockPlayerFieldControls();
}
pub fn HideStartMenu() {
    PlaySE(SE_SELECT);
    HideStartMenuWindow();
}
pub fn AppendToList(
    list: crate::global::Loan<'_, u8>,
    mut pos: crate::global::Loan<'_, u8>,
    newEntry: u8,
) {
    *list.at(*pos) = newEntry;
    *pos += 1;
}
