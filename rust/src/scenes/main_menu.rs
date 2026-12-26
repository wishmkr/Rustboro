//! Translated from `src/main_menu.c` by tools/rustport/c2rs.py.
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
    clippy::eq_op,
    clippy::if_same_then_else,
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    clippy::useless_transmute,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::LoadBgTiles;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    FillBgTilemapBufferRect_Palette0, HideBg, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagGet, IsMysteryGiftEnabled, IsNationalPokedexEnabled};
use crate::field_effect::{AddNewGameBirchObject, CreateTrainerSprite};
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::international_string_util::GetStringRightAlignXOffset;
use crate::link::IsWirelessAdapterConnected;
use crate::list_menu::{
    AddScrollIndicatorArrowPair, RemoveScrollIndicatorArrowPair,
    Task_ScrollIndicatorArrowPairOnMainMenu,
};
use crate::menu::{
    AddTextPrinterForMessage, AddTextPrinterParameterized3, AddTextPrinterWithCallbackForMessage,
    ClearStdWindowAndFrame, CreateWindowTemplate, CreateYesNoMenu, InitMenuInUpperLeftCornerNormal,
    Menu_GetCursorPos, Menu_ProcessInputNoWrap, Menu_ProcessInputNoWrapClearOnChoose,
    PrintMenuTable, RunTextPrintersAndIsPrinter0Active,
};
use crate::mystery_event_menu::CB2_InitMysteryEventMenu;
use crate::mystery_gift_menu::{CB2_InitEReader, CB2_InitMysteryGift};
use crate::naming_screen::DoNamingScreen;
use crate::option_menu::CB2_InitOptionMenu;
use crate::overworld::{CB2_ContinueSavedGame, CB2_NewGame};
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::pokeball::CreatePokeballSpriteToReleaseMon;
use crate::pokedex::{GetHoennPokedexCount, GetNationalPokedexCount};
use crate::pokemon::FacilityClassToPicIndex;
use crate::random::Random;
use crate::rtc::RtcGetErrorStatus;
use crate::save::gSaveFileStatus;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::{FadeOutBGM, PlayBGM, PlaySE};
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::gStringVar4;
use crate::string_util::{ConvertIntToDecimalStringN, StringExpandPlaceholders};
use crate::task::gTasks;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{task_get, task_set, task_set_func};
use crate::text::{
    DeactivateAllTextPrinters, GetFontAttribute, IsTextPrinterActive, RunTextPrinters,
};
use crate::text_window::LoadMessageBoxGfx;
use crate::title_screen::CB2_InitTitleScreen;
use crate::trainer_pokemon_sprites::{
    CreateMonPicSprite_Affine, FreeAndDestroyMonPicSprite, ResetAllPicSprites,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect,
    FreeAllWindowBuffers, GetWindowAttribute, PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CallWindowFunction` with this module's view of its types.
#[inline]
fn CallWindowFunction(a0: u8, a1: Option<fn(u8, u8, u8, u8, u8, u8)>) {
    crate::window::CallWindowFunction(a0, a1.unwrap_or_else(|| crate::c::missing()));
}
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `InitBgFromTemplate` with this module's view of its types.
#[inline]
fn InitBgFromTemplate(a0: &crate::global::Global<BgTemplate>) {
    crate::bg::InitBgFromTemplate(crate::global::View::of_cell(a0).cast());
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
// The C's names for task and sprite data slots.
const tMainTask: usize = 0;
const tMenuType: usize = 0;
const tAlphaCoeff1: usize = 1;
const tCurrItem: usize = 1;
const tPalIndex: usize = 1;
const tAlphaCoeff2: usize = 2;
const tDelayBefore: usize = 2;
const tPlayerSpriteId: usize = 2;
const tDelay: usize = 3;
const tBG1HOFS: usize = 4;
const tDelayTimer: usize = 4;
const tIsDoneFadingSprites: usize = 5;
const tPlayerGender: usize = 6;
const tTimer: usize = 7;
const tBirchSpriteId: usize = 8;
const tLotadSpriteId: usize = 9;
const tBrendanSpriteId: usize = 10;
const tMaySpriteId: usize = 11;
const tScrollArrowTaskId: usize = 13;
const tIsScrolled: usize = 14;
const tArrowTaskIsScrolled: usize = 15;
const tWirelessAdapterConnected: usize = 15;
// Data tables (translate with cdata.py): sBirchSpeechBgPals sBirchSpeechShadowGfx sBirchSpeechBgMap sBirchSpeechBgGradientPal sWindowTemplates_MainMenu sNewGameBirchSpeechTextWindows sMainMenuBgPal sMainMenuTextPal sTextColor_Headers sTextColor_MenuInfo sMainMenuBgTemplates sBirchBgTemplate sScrollArrowsTemplate_MainMenu sSpriteAffineAnim_PlayerShrink sSpriteAffineAnimTable_PlayerShrink sMenuActions_Gender sMalePresetNames sFemalePresetNames

const ACTION_CONTINUE: u8 = 1;
const ACTION_EREADER: u8 = 5;
const ACTION_INVALID: u8 = 6;
const ACTION_MYSTERY_EVENTS: u8 = 4;
const ACTION_MYSTERY_GIFT: u8 = 3;
const ACTION_NEW_GAME: u8 = 0;
const ACTION_OPTION: u8 = 2;
const BIRCH_DLG_BASE_TILE_NUM: u16 = 252;
const HAS_MYSTERY_EVENTS: i16 = 3;
const HAS_MYSTERY_GIFT: i16 = 2;
const HAS_NO_SAVED_GAME: i16 = 0;
const HAS_SAVED_GAME: i16 = 1;
const MAIN_MENU_BORDER_TILE: u16 = 469;
const OPTION_MENU_FLAG: i32 = 32768;

static sBirchBgTemplate: Table<BgTemplate> =
    Table((&raw const crate::data::main_menu::sBirchBgTemplate).cast());
static sBirchSpeechBgGradientPal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::main_menu::sBirchSpeechBgGradientPal).cast());
static sBirchSpeechBgMap: Table<CArray<u32, 74>> =
    Table((&raw const crate::data::main_menu::sBirchSpeechBgMap).cast());
static sBirchSpeechBgPals: Table<CArray<CArray<u16, 16>, 2>> =
    Table((&raw const crate::data::main_menu::sBirchSpeechBgPals).cast());
static sBirchSpeechShadowGfx: Table<CArray<u32, 109>> =
    Table((&raw const crate::data::main_menu::sBirchSpeechShadowGfx).cast());
static sFemalePresetNames: Table<CArray<crate::global::Link<u8>, 20>> =
    Table((&raw const crate::data::main_menu::sFemalePresetNames).cast());
static sMainMenuBgPal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::main_menu::sMainMenuBgPal).cast());
static sMainMenuBgTemplates: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::main_menu::sMainMenuBgTemplates).cast());
static sMainMenuTextPal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::main_menu::sMainMenuTextPal).cast());
static sMalePresetNames: Table<CArray<crate::global::Link<u8>, 20>> =
    Table((&raw const crate::data::main_menu::sMalePresetNames).cast());
static sMenuActions_Gender: Table<CArray<MenuAction, 2>> =
    Table((&raw const crate::data::main_menu::sMenuActions_Gender).cast());
static sNewGameBirchSpeechTextWindows: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::main_menu::sNewGameBirchSpeechTextWindows).cast());
static sScrollArrowsTemplate_MainMenu: Table<ScrollArrowsTemplate> =
    Table((&raw const crate::data::main_menu::sScrollArrowsTemplate_MainMenu).cast());
static sSpriteAffineAnimTable_PlayerShrink: Table<CArray<crate::global::Rom<AffineAnimCmd>, 1>> =
    Table((&raw const crate::data::main_menu::sSpriteAffineAnimTable_PlayerShrink).cast());
static sTextColor_Headers: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::main_menu::sTextColor_Headers).cast());
static sTextColor_MenuInfo: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::main_menu::sTextColor_MenuInfo).cast());
static sWindowTemplates_MainMenu: Table<CArray<WindowTemplate, 9>> =
    Table((&raw const crate::data::main_menu::sWindowTemplates_MainMenu).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sStartedPokeBallTask: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurrItemAndOptionMenuCheck: crate::global::Global<u16> =
    crate::global::Global::new(0);
pub(crate) static sBirchSpeechMainTaskId: crate::global::Global<u8> = crate::global::Global::new(0);

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Link<u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `GetWindowFrameTilesPal` with this module's view of its types.
#[inline]
fn GetWindowFrameTilesPal(a0: u8) -> crate::global::Link<TilesPal> {
    // SAFETY: a table in ROM.
    crate::text_window::GetWindowFrameTilesPal(a0).link().cast()
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

pub(crate) fn CB2_MainMenu() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_MainMenu() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub fn CB2_InitMainMenu() {
    InitMainMenu(FALSE);
}
pub fn CB2_ReinitMainMenu() {
    InitMainMenu(TRUE);
}
fn InitMainMenu(returningFromOptionsMenu: u8) -> u32 {
    SetVBlankCallback(None);
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    SetGpuReg(REG_OFFSET_BG2HOFS, 0);
    SetGpuReg(REG_OFFSET_BG2VOFS, 0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    SetGpuReg(REG_OFFSET_BG0HOFS, 0);
    SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(VRAM as usize as *mut c_void as usize as u32);
                    dmaRegs.at(2).write_volatile(0x8100c000);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(OAM as i32 as usize as *mut c_void as usize as u32);
                    dmaRegs.at(2).write_volatile(0x85000100);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(83886082_usize as *mut c_void as usize as u32);
                    dmaRegs.at(2).write_volatile(0x810001ff);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    ResetPaletteFade();
    LoadPalette(
        crate::global::Rom::of(&*sMainMenuBgPal).link().cast(),
        0,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sMainMenuTextPal).link().cast(),
        240,
        32,
    );
    ScanlineEffect_Stop();
    ResetTasks();
    ResetSpriteData();
    FreeAllSpritePalettes();
    if returningFromOptionsMenu != 0 {
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
    } else {
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 65535);
    }
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sMainMenuBgTemplates), 2);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    InitWindows(crate::global::Rom::of(&sWindowTemplates_MainMenu[0]));
    DeactivateAllTextPrinters();
    LoadMainMenuWindowFrameTiles(0, MAIN_MENU_BORDER_TILE);
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    SetGpuReg(REG_OFFSET_WININ, 0);
    SetGpuReg(REG_OFFSET_WINOUT, 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    EnableInterrupts(1);
    SetVBlankCallback(Some(VBlankCB_MainMenu));
    SetMainCallback2(Some(CB2_MainMenu));
    SetGpuReg(REG_OFFSET_DISPCNT, 12352);
    ShowBg(0);
    HideBg(1);
    CreateTask(Some(Task_MainMenuCheckSaveFile), 0);
    0
}
pub(crate) fn Task_MainMenuCheckSaveFile(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetGpuReg(REG_OFFSET_WIN0H, 0);
        SetGpuReg(REG_OFFSET_WIN0V, 0);
        SetGpuReg(REG_OFFSET_WININ, 17);
        SetGpuReg(REG_OFFSET_WINOUT, 49);
        SetGpuReg(REG_OFFSET_BLDCNT, 193);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        SetGpuReg(REG_OFFSET_BLDY, 7);
        if IsWirelessAdapterConnected() != 0 {
            *data.at(15) = TRUE as i16;
        }
        match gSaveFileStatus.get() {
            1 => {
                *data = HAS_SAVED_GAME;
                if IsMysteryGiftEnabled() != 0 {
                    *data += 1;
                }
                task_set_func(taskId, Some(Task_MainMenuCheckBattery));
            }
            SAVE_STATUS_CORRUPT => {
                CreateMainMenuErrorWindow(crate::global::Link::table(
                    &crate::data::strings::gText_SaveFileErased,
                ));
                *data = HAS_NO_SAVED_GAME;
                task_set_func(taskId, Some(Task_WaitForSaveFileErrorWindow));
            }
            255 => {
                CreateMainMenuErrorWindow(crate::global::Link::table(
                    &crate::data::strings::gText_SaveFileCorrupted,
                ));
                task_set_func(taskId, Some(Task_WaitForSaveFileErrorWindow));
                *data = HAS_SAVED_GAME;
                if IsMysteryGiftEnabled() == TRUE as u32 {
                    *data += 1;
                }
            }
            SAVE_STATUS_NO_FLASH => {
                CreateMainMenuErrorWindow(crate::global::Link::table(
                    &crate::data::strings::gJPText_No1MSubCircuit,
                ));
                task_set(taskId, tMenuType, HAS_NO_SAVED_GAME);
                task_set_func(taskId, Some(Task_WaitForSaveFileErrorWindow));
            }
            _ => {
                *data = HAS_NO_SAVED_GAME;
                task_set_func(taskId, Some(Task_MainMenuCheckBattery));
            }
        }
        if sCurrItemAndOptionMenuCheck.get() as i32 & OPTION_MENU_FLAG != 0 {
            match *data {
                HAS_NO_SAVED_GAME | HAS_SAVED_GAME => {
                    sCurrItemAndOptionMenuCheck.set(*data as u16 + 1);
                }
                HAS_MYSTERY_GIFT => {
                    sCurrItemAndOptionMenuCheck.set(3);
                }
                HAS_MYSTERY_EVENTS => {
                    sCurrItemAndOptionMenuCheck.set(4);
                }
                _ => {}
            }
        }
        sCurrItemAndOptionMenuCheck.set(sCurrItemAndOptionMenuCheck.get() & 32767);
        *data.at(1) = sCurrItemAndOptionMenuCheck.get() as i16;
        *data.at(12) = *data + 2;
    }
}
pub(crate) fn Task_WaitForSaveFileErrorWindow(taskId: u8) {
    RunTextPrinters();
    if IsTextPrinterActive(7) == 0 && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        ClearWindowTilemap(7);
        ClearMainMenuWindowTilemap(
            crate::global::Rom::of(&sWindowTemplates_MainMenu[7])
                .link()
                .r(),
        );
        task_set_func(taskId, Some(Task_MainMenuCheckBattery));
    }
}
pub(crate) fn Task_MainMenuCheckBattery(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetGpuReg(REG_OFFSET_WIN0H, 0);
        SetGpuReg(REG_OFFSET_WIN0V, 0);
        SetGpuReg(REG_OFFSET_WININ, 17);
        SetGpuReg(REG_OFFSET_WINOUT, 49);
        SetGpuReg(REG_OFFSET_BLDCNT, 193);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        SetGpuReg(REG_OFFSET_BLDY, 7);
        if RtcGetErrorStatus() as i32 & RTC_ERR_FLAG_MASK == 0 {
            task_set_func(taskId, Some(Task_DisplayMainMenu));
        } else {
            CreateMainMenuErrorWindow(crate::global::Link::table(
                &crate::data::strings::gText_BatteryRunDry,
            ));
            task_set_func(taskId, Some(Task_WaitForBatteryDryErrorWindow));
        }
    }
}
pub(crate) fn Task_WaitForBatteryDryErrorWindow(taskId: u8) {
    RunTextPrinters();
    if IsTextPrinterActive(7) == 0 && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        ClearWindowTilemap(7);
        ClearMainMenuWindowTilemap(
            crate::global::Rom::of(&sWindowTemplates_MainMenu[7])
                .link()
                .r(),
        );
        task_set_func(taskId, Some(Task_DisplayMainMenu));
    }
}
pub(crate) fn Task_DisplayMainMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut palette: u16 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetGpuReg(REG_OFFSET_WIN0H, 0);
        SetGpuReg(REG_OFFSET_WIN0V, 0);
        SetGpuReg(REG_OFFSET_WININ, 17);
        SetGpuReg(REG_OFFSET_WINOUT, 49);
        SetGpuReg(REG_OFFSET_BLDCNT, 193);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        SetGpuReg(REG_OFFSET_BLDY, 7);
        palette = 0;
        LoadPalette(crate::global::Loan::of(&mut palette).cast(), 254, 2);
        palette = 32767;
        LoadPalette(crate::global::Loan::of(&mut palette).cast(), 250, 2);
        palette = 12684;
        LoadPalette(crate::global::Loan::of(&mut palette).cast(), 251, 2);
        palette = 26458;
        LoadPalette(crate::global::Loan::of(&mut palette).cast(), 252, 2);
        if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
            palette = 32260;
            LoadPalette(crate::global::Loan::of(&mut palette).cast(), 241, 2);
        } else {
            palette = 21631;
            LoadPalette(crate::global::Loan::of(&mut palette).cast(), 241, 2);
        }
        match task_get(taskId, tMenuType) {
            HAS_SAVED_GAME => {
                FillWindowPixelBuffer(2, 170);
                FillWindowPixelBuffer(3, 170);
                FillWindowPixelBuffer(4, 170);
                AddTextPrinterParameterized3(
                    2,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuContinue),
                );
                AddTextPrinterParameterized3(
                    3,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuNewGame),
                );
                AddTextPrinterParameterized3(
                    4,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuOption),
                );
                MainMenu_FormatSavegameText();
                PutWindowTilemap(2);
                PutWindowTilemap(3);
                PutWindowTilemap(4);
                CopyWindowToVram(2, COPYWIN_GFX);
                CopyWindowToVram(3, COPYWIN_GFX);
                CopyWindowToVram(4, COPYWIN_GFX);
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[2])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[3])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[4])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
            }
            HAS_MYSTERY_GIFT => {
                FillWindowPixelBuffer(2, 170);
                FillWindowPixelBuffer(3, 170);
                FillWindowPixelBuffer(4, 170);
                FillWindowPixelBuffer(5, 170);
                AddTextPrinterParameterized3(
                    2,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuContinue),
                );
                AddTextPrinterParameterized3(
                    3,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuNewGame),
                );
                AddTextPrinterParameterized3(
                    4,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuMysteryGift),
                );
                AddTextPrinterParameterized3(
                    5,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuOption),
                );
                MainMenu_FormatSavegameText();
                PutWindowTilemap(2);
                PutWindowTilemap(3);
                PutWindowTilemap(4);
                PutWindowTilemap(5);
                CopyWindowToVram(2, COPYWIN_GFX);
                CopyWindowToVram(3, COPYWIN_GFX);
                CopyWindowToVram(4, COPYWIN_GFX);
                CopyWindowToVram(5, COPYWIN_GFX);
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[2])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[3])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[4])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[5])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
            }
            HAS_MYSTERY_EVENTS => {
                FillWindowPixelBuffer(2, 170);
                FillWindowPixelBuffer(3, 170);
                FillWindowPixelBuffer(4, 170);
                FillWindowPixelBuffer(5, 170);
                FillWindowPixelBuffer(6, 170);
                AddTextPrinterParameterized3(
                    2,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuContinue),
                );
                AddTextPrinterParameterized3(
                    3,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuNewGame),
                );
                AddTextPrinterParameterized3(
                    4,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuMysteryGift2),
                );
                AddTextPrinterParameterized3(
                    5,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuMysteryEvents),
                );
                AddTextPrinterParameterized3(
                    6,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuOption),
                );
                MainMenu_FormatSavegameText();
                PutWindowTilemap(2);
                PutWindowTilemap(3);
                PutWindowTilemap(4);
                PutWindowTilemap(5);
                PutWindowTilemap(6);
                CopyWindowToVram(2, COPYWIN_GFX);
                CopyWindowToVram(3, COPYWIN_GFX);
                CopyWindowToVram(4, COPYWIN_GFX);
                CopyWindowToVram(5, COPYWIN_GFX);
                CopyWindowToVram(6, COPYWIN_GFX);
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[2])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[3])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[4])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[5])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[6])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                *data.at(13) = AddScrollIndicatorArrowPair(
                    crate::global::Rom::of(&*sScrollArrowsTemplate_MainMenu)
                        .link()
                        .r(),
                    crate::global::Loan::to(&sCurrItemAndOptionMenuCheck),
                ) as i16;
                task_set_func(*data.at(13), Some(Task_ScrollIndicatorArrowPairOnMainMenu));
                if sCurrItemAndOptionMenuCheck.get() == 4 {
                    ChangeBgY(0, 0x2000, BG_COORD_ADD);
                    ChangeBgY(1, 0x2000, BG_COORD_ADD);
                    *data.at(14) = TRUE as i16;
                    task_set(*data.at(13), tArrowTaskIsScrolled, TRUE as i16);
                }
            }
            _ => {
                FillWindowPixelBuffer(0, 170);
                FillWindowPixelBuffer(1, 170);
                AddTextPrinterParameterized3(
                    0,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuNewGame),
                );
                AddTextPrinterParameterized3(
                    1,
                    FONT_NORMAL,
                    0,
                    1,
                    crate::global::Link::first(&sTextColor_Headers),
                    TEXT_SKIP_DRAW as i8,
                    crate::global::Link::table(&crate::data::strings::gText_MainMenuOption),
                );
                PutWindowTilemap(0);
                PutWindowTilemap(1);
                CopyWindowToVram(0, COPYWIN_GFX);
                CopyWindowToVram(1, COPYWIN_GFX);
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[0])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
                DrawMainMenuWindowBorder(
                    crate::global::Rom::of(&sWindowTemplates_MainMenu[1])
                        .link()
                        .r(),
                    MAIN_MENU_BORDER_TILE,
                );
            }
        }
        task_set_func(taskId, Some(Task_HighlightSelectedMainMenuItem));
    }
}
pub(crate) fn Task_HighlightSelectedMainMenuItem(taskId: u8) {
    HighlightSelectedMainMenuItem(
        task_get(taskId, tMenuType) as u8,
        task_get(taskId, tCurrItem) as u8,
        task_get(taskId, tIsScrolled),
    );
    task_set_func(taskId, Some(Task_HandleMainMenuInput));
}
pub(crate) fn HandleMainMenuInput(taskId: u8) -> u8 {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        IsWirelessAdapterConnected();
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
        task_set_func(taskId, Some(Task_HandleMainMenuAPressed));
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_SELECT);
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 65535);
        SetGpuReg(REG_OFFSET_WIN0H, DISPLAY_WIDTH);
        SetGpuReg(REG_OFFSET_WIN0V, DISPLAY_HEIGHT);
        task_set_func(taskId, Some(Task_HandleMainMenuBPressed));
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 && *data.at(1) > 0 {
        if *data == HAS_MYSTERY_EVENTS && *data.at(14) == 1 && *data.at(1) == 1 {
            ChangeBgY(0, 0x2000, BG_COORD_SUB);
            ChangeBgY(1, 0x2000, BG_COORD_SUB);
            task_set(*data.at(13), tArrowTaskIsScrolled, {
                *data.at(14) = FALSE as i16;
                *data.at(14)
            });
        }
        *data.at(1) -= 1;
        sCurrItemAndOptionMenuCheck.set(*data.at(1) as u16);
        return TRUE;
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
        && (*data.at(1) as i32) < *data.at(12) as i32 - 1
    {
        if *data == HAS_MYSTERY_EVENTS && *data.at(1) == 3 && *data.at(14) == FALSE as i16 {
            ChangeBgY(0, 0x2000, BG_COORD_ADD);
            ChangeBgY(1, 0x2000, BG_COORD_ADD);
            task_set(*data.at(13), tArrowTaskIsScrolled, {
                *data.at(14) = TRUE as i16;
                *data.at(14)
            });
        }
        *data.at(1) += 1;
        sCurrItemAndOptionMenuCheck.set(*data.at(1) as u16);
        return TRUE;
    }
    FALSE
}
pub(crate) fn Task_HandleMainMenuInput(taskId: u8) {
    if HandleMainMenuInput(taskId) != 0 {
        task_set_func(taskId, Some(Task_HighlightSelectedMainMenuItem));
    }
}
pub(crate) fn Task_HandleMainMenuAPressed(taskId: u8) {
    let mut wirelessAdapterConnected: u8 = 0;
    let mut action: u8 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        if task_get(taskId, tMenuType) == HAS_MYSTERY_EVENTS {
            RemoveScrollIndicatorArrowPair(task_get(taskId, tScrollArrowTaskId) as u8);
        }
        ClearStdWindowAndFrame(0, TRUE);
        ClearStdWindowAndFrame(1, 1);
        ClearStdWindowAndFrame(2, TRUE);
        ClearStdWindowAndFrame(3, TRUE);
        ClearStdWindowAndFrame(4, TRUE);
        ClearStdWindowAndFrame(5, TRUE);
        ClearStdWindowAndFrame(6, TRUE);
        ClearStdWindowAndFrame(7, TRUE);
        wirelessAdapterConnected = IsWirelessAdapterConnected();
        match task_get(taskId, tMenuType) {
            HAS_SAVED_GAME => match task_get(taskId, tCurrItem) {
                1 => {
                    action = ACTION_NEW_GAME;
                }
                2 => {
                    action = ACTION_OPTION;
                }
                _ => {
                    action = ACTION_CONTINUE;
                }
            },
            HAS_MYSTERY_GIFT => match task_get(taskId, tCurrItem) {
                1 => {
                    action = ACTION_NEW_GAME;
                }
                2 => {
                    action = ACTION_MYSTERY_GIFT;
                    if wirelessAdapterConnected == 0 {
                        action = ACTION_INVALID;
                        task_set(taskId, tMenuType, HAS_NO_SAVED_GAME);
                    }
                }
                3 => {
                    action = ACTION_OPTION;
                }
                _ => {
                    action = ACTION_CONTINUE;
                }
            },
            HAS_MYSTERY_EVENTS => match task_get(taskId, tCurrItem) {
                1 => {
                    action = ACTION_NEW_GAME;
                }
                2 => {
                    if task_get(taskId, tWirelessAdapterConnected) != 0 {
                        action = ACTION_MYSTERY_GIFT;
                        if wirelessAdapterConnected == 0 {
                            action = ACTION_INVALID;
                            task_set(taskId, tMenuType, HAS_NO_SAVED_GAME);
                        }
                    } else if wirelessAdapterConnected != 0 {
                        action = ACTION_INVALID;
                        task_set(taskId, tMenuType, HAS_SAVED_GAME);
                    } else {
                        action = ACTION_EREADER;
                    }
                }
                3 => {
                    if wirelessAdapterConnected != 0 {
                        action = ACTION_INVALID;
                        task_set(taskId, tMenuType, HAS_MYSTERY_GIFT);
                    } else {
                        action = ACTION_MYSTERY_EVENTS;
                    }
                }
                4 => {
                    action = ACTION_OPTION;
                }
                _ => {
                    action = ACTION_CONTINUE;
                }
            },
            _ => match task_get(taskId, tCurrItem) {
                1 => {
                    action = ACTION_OPTION;
                }
                _ => {
                    action = ACTION_NEW_GAME;
                }
            },
        }
        ChangeBgY(0, 0, BG_COORD_SET);
        ChangeBgY(1, 0, BG_COORD_SET);
        match action {
            ACTION_CONTINUE => {
                crate::gl!(gPlttBufferUnfaded[0] = 0);
                crate::gl!(gPlttBufferFaded[0] = 0);
                SetMainCallback2(Some(CB2_ContinueSavedGame));
                DestroyTask(taskId);
            }
            ACTION_OPTION => {
                crate::gl!(gMain.savedCallback = Some(CB2_ReinitMainMenu));
                SetMainCallback2(Some(CB2_InitOptionMenu));
                DestroyTask(taskId);
            }
            ACTION_MYSTERY_GIFT => {
                SetMainCallback2(Some(CB2_InitMysteryGift));
                DestroyTask(taskId);
            }
            ACTION_MYSTERY_EVENTS => {
                SetMainCallback2(Some(CB2_InitMysteryEventMenu));
                DestroyTask(taskId);
            }
            ACTION_EREADER => {
                SetMainCallback2(Some(CB2_InitEReader));
                DestroyTask(taskId);
            }
            ACTION_INVALID => {
                task_set(taskId, tCurrItem, 0);
                task_set_func(taskId, Some(Task_DisplayMainMenuInvalidActionError));
                crate::gl!(gPlttBufferUnfaded[241] = 32767);
                crate::gl!(gPlttBufferFaded[241] = 32767);
                SetGpuReg(REG_OFFSET_BG2HOFS, 0);
                SetGpuReg(REG_OFFSET_BG2VOFS, 0);
                SetGpuReg(REG_OFFSET_BG1HOFS, 0);
                SetGpuReg(REG_OFFSET_BG1VOFS, 0);
                SetGpuReg(REG_OFFSET_BG0HOFS, 0);
                SetGpuReg(REG_OFFSET_BG0VOFS, 0);
                BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
                return;
            }
            _ => {
                crate::gl!(gPlttBufferUnfaded[0] = 0);
                crate::gl!(gPlttBufferFaded[0] = 0);
                task_set_func(taskId, Some(Task_NewGameBirchSpeech_Init));
            }
        }
        FreeAllWindowBuffers();
        if action != ACTION_OPTION {
            sCurrItemAndOptionMenuCheck.set(0);
        } else {
            sCurrItemAndOptionMenuCheck
                .set(sCurrItemAndOptionMenuCheck.get() | (OPTION_MENU_FLAG as u16));
        }
    }
}
pub(crate) fn Task_HandleMainMenuBPressed(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if task_get(taskId, tMenuType) == HAS_MYSTERY_EVENTS {
            RemoveScrollIndicatorArrowPair(task_get(taskId, tScrollArrowTaskId) as u8);
        }
        sCurrItemAndOptionMenuCheck.set(0);
        FreeAllWindowBuffers();
        SetMainCallback2(Some(CB2_InitTitleScreen));
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_DisplayMainMenuInvalidActionError(taskId: u8) {
    match task_get(taskId, tCurrItem) {
        0 => {
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            match task_get(taskId, tMenuType) {
                0 => {
                    CreateMainMenuErrorWindow(crate::global::Link::table(
                        &crate::data::strings::gText_WirelessNotConnected,
                    ));
                }
                1 => {
                    CreateMainMenuErrorWindow(crate::global::Link::table(
                        &crate::data::strings::gText_MysteryGiftCantUse,
                    ));
                }
                2 => {
                    CreateMainMenuErrorWindow(crate::global::Link::table(
                        &crate::data::strings::gText_MysteryEventsCantUse,
                    ));
                }
                _ => {}
            }
            task_set(taskId, tCurrItem, task_get(taskId, tCurrItem) + 1);
        }
        1 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                task_set(taskId, tCurrItem, task_get(taskId, tCurrItem) + 1);
            }
        }
        2 => {
            RunTextPrinters();
            if IsTextPrinterActive(7) == 0 {
                task_set(taskId, tCurrItem, task_get(taskId, tCurrItem) + 1);
            }
        }
        3 if crate::gl!(gMain.newKeys) as i32 & 3 != 0 => {
            PlaySE(SE_SELECT);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            task_set_func(taskId, Some(Task_HandleMainMenuBPressed));
        }
        _ => {}
    }
}
fn HighlightSelectedMainMenuItem(menuType: u8, selectedMenuItem: u8, isScrolled: i16) {
    SetGpuReg(REG_OFFSET_WIN0H, 2535);
    match menuType {
        1 => match selectedMenuItem {
            1 => {
                SetGpuReg(REG_OFFSET_WIN0V, 16735);
            }
            2 => {
                SetGpuReg(REG_OFFSET_WIN0V, 24959);
            }
            _ => {
                SetGpuReg(REG_OFFSET_WIN0V, 319);
            }
        },
        2 => match selectedMenuItem {
            1 => {
                SetGpuReg(REG_OFFSET_WIN0V, 16735);
            }
            2 => {
                SetGpuReg(REG_OFFSET_WIN0V, 24959);
            }
            3 => {
                SetGpuReg(REG_OFFSET_WIN0V, 33183);
            }
            _ => {
                SetGpuReg(REG_OFFSET_WIN0V, 319);
            }
        },
        3 => match selectedMenuItem {
            1 => {
                if isScrolled != 0 {
                    SetGpuReg(REG_OFFSET_WIN0V, 8511);
                } else {
                    SetGpuReg(REG_OFFSET_WIN0V, 16735);
                }
            }
            2 => {
                if isScrolled != 0 {
                    SetGpuReg(REG_OFFSET_WIN0V, 16735);
                } else {
                    SetGpuReg(REG_OFFSET_WIN0V, 24959);
                }
            }
            3 => {
                if isScrolled != 0 {
                    SetGpuReg(REG_OFFSET_WIN0V, 24959);
                } else {
                    SetGpuReg(REG_OFFSET_WIN0V, 33183);
                }
            }
            4 => {
                SetGpuReg(REG_OFFSET_WIN0V, 33183);
            }
            _ => {
                SetGpuReg(REG_OFFSET_WIN0V, 319);
            }
        },
        _ => match selectedMenuItem {
            1 => {
                SetGpuReg(REG_OFFSET_WIN0V, 8511);
            }
            _ => {
                SetGpuReg(REG_OFFSET_WIN0V, 287);
            }
        },
    }
}
pub(crate) fn Task_NewGameBirchSpeech_Init(taskId: u8) {
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    InitBgFromTemplate(crate::global::Rom::of(&*sBirchBgTemplate).link().r());
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    SetGpuReg(REG_OFFSET_WININ, 0);
    SetGpuReg(REG_OFFSET_WINOUT, 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    LZ77UnCompVram(crate::global::Link::first(&sBirchSpeechShadowGfx), {
        crate::global::Link::<u8>::vram(VRAM as usize).cast()
    });
    LZ77UnCompVram(
        crate::global::Link::first(&sBirchSpeechBgMap),
        crate::global::Link::<u8>::vram(0x6003800),
    );
    LoadPalette(
        crate::global::Rom::of(&*sBirchSpeechBgPals).link().cast(),
        0,
        64,
    );
    LoadPalette(
        {
            crate::global::Rom::of(&sBirchSpeechBgGradientPal[8])
                .link()
                .cast()
        },
        1,
        16,
    );
    ScanlineEffect_Stop();
    ResetSpriteData();
    FreeAllSpritePalettes();
    ResetAllPicSprites();
    AddBirchSpeechObjects(taskId);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
    task_set(taskId, tBG1HOFS, 0);
    task_set_func(taskId, Some(Task_NewGameBirchSpeech_WaitToShowBirch));
    task_set(taskId, tPlayerSpriteId, SPRITE_NONE as i16);
    task_set(taskId, 3, 0xFF);
    task_set(taskId, tTimer, 0xD8);
    PlayBGM(MUS_ROUTE122);
    ShowBg(0);
    ShowBg(1);
}
pub(crate) fn Task_NewGameBirchSpeech_WaitToShowBirch(taskId: u8) {
    let mut spriteId: u8 = 0;
    if task_get(taskId, tTimer) != 0 {
        task_set(taskId, tTimer, task_get(taskId, tTimer) - 1);
    } else {
        spriteId = task_get(taskId, tBirchSpriteId) as u8;
        crate::gl!(gSprites[spriteId].x = 136);
        crate::gl!(gSprites[spriteId].y = 60);
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
        crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_BLEND));
        NewGameBirchSpeech_StartFadeInTarget1OutTarget2(taskId, 10);
        NewGameBirchSpeech_StartFadePlatformOut(taskId, 20);
        task_set(taskId, tTimer, 80);
        task_set_func(
            taskId,
            Some(Task_NewGameBirchSpeech_WaitForSpriteFadeInWelcome),
        );
    }
}
pub(crate) fn Task_NewGameBirchSpeech_WaitForSpriteFadeInWelcome(taskId: u8) {
    if task_get(taskId, tIsDoneFadingSprites) != 0 {
        crate::gl!(
            gSprites[task_get(taskId, tBirchSpriteId)]
                .oam
                .set_objMode(ST_OAM_OBJ_NORMAL as u32)
        );
        if task_get(taskId, tTimer) != 0 {
            task_set(taskId, tTimer, task_get(taskId, tTimer) - 1);
        } else {
            InitWindows(crate::global::Rom::of(&sNewGameBirchSpeechTextWindows[0]));
            LoadMainMenuWindowFrameTiles(0, 0xF3);
            LoadMessageBoxGfx(0, BIRCH_DLG_BASE_TILE_NUM, 240);
            NewGameBirchSpeech_ShowDialogueWindow(0, 1);
            PutWindowTilemap(0);
            CopyWindowToVram(0, COPYWIN_GFX);
            NewGameBirchSpeech_ClearWindow(0);
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::label!(gText_Birch_Welcome),
            );
            AddTextPrinterForMessage(TRUE);
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_ThisIsAPokemon));
        }
    }
}
pub(crate) fn Task_NewGameBirchSpeech_ThisIsAPokemon(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 && RunTextPrintersAndIsPrinter0Active() == 0 {
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_MainSpeech));
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_ThisIsAPokemon),
        );
        AddTextPrinterWithCallbackForMessage(
            TRUE,
            Some(NewGameBirchSpeech_WaitForThisIsPokemonText),
        );
        sBirchSpeechMainTaskId.set(taskId);
    }
}
pub(crate) fn Task_NewGameBirchSpeech_MainSpeech(taskId: u8) {
    if RunTextPrintersAndIsPrinter0Active() == 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::label!(gText_Birch_MainSpeech),
        );
        AddTextPrinterForMessage(TRUE);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_AndYouAre));
    }
}
pub(crate) fn Task_NewGameBirchSpeechSub_InitPokeBall(taskId: u8) {
    let spriteId: u8 = task_get(sBirchSpeechMainTaskId.get(), tLotadSpriteId) as u8;
    crate::gl!(gSprites[spriteId].x = 100);
    crate::gl!(gSprites[spriteId].y = 75);
    crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
    crate::gl!(gSprites[spriteId].data[0] = 0);
    CreatePokeballSpriteToReleaseMon(
        spriteId,
        crate::gl!(gSprites[spriteId].oam.paletteNum()) as u8,
        112,
        58,
        0,
        0,
        32,
        PALETTES_BG,
        SPECIES_LOTAD,
    );
    task_set_func(taskId, Some(Task_NewGameBirchSpeechSub_WaitForLotad));
    task_set(sBirchSpeechMainTaskId.get(), tTimer, 0);
}
pub(crate) fn Task_NewGameBirchSpeechSub_WaitForLotad(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i0 = task_get(sBirchSpeechMainTaskId.get(), tLotadSpriteId);
        crate::gl!(&gSprites[gl_i0])
    };
    match *data {
        0 => {
            if crate::gl!(sprite.callback)
                != Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
            {
                return;
            }
            crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
        }
        1 => {
            if task_get(sBirchSpeechMainTaskId.get(), tTimer) >= 96 {
                DestroyTask(taskId);
                if task_get(sBirchSpeechMainTaskId.get(), tTimer) < 0x4000 {
                    task_set(
                        sBirchSpeechMainTaskId.get(),
                        tTimer,
                        task_get(sBirchSpeechMainTaskId.get(), tTimer) + 1,
                    );
                }
            }
            return;
        }
        _ => {}
    }
    *data += 1;
    if task_get(sBirchSpeechMainTaskId.get(), tTimer) < 0x4000 {
        task_set(
            sBirchSpeechMainTaskId.get(),
            tTimer,
            task_get(sBirchSpeechMainTaskId.get(), tTimer) + 1,
        );
    }
}
pub(crate) fn Task_NewGameBirchSpeech_AndYouAre(taskId: u8) {
    if RunTextPrintersAndIsPrinter0Active() == 0 {
        sStartedPokeBallTask.set(FALSE);
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::label!(gText_Birch_AndYouAre),
        );
        AddTextPrinterForMessage(TRUE);
        task_set_func(
            taskId,
            Some(Task_NewGameBirchSpeech_StartBirchLotadPlatformFade),
        );
    }
}
pub(crate) fn Task_NewGameBirchSpeech_StartBirchLotadPlatformFade(taskId: u8) {
    if RunTextPrintersAndIsPrinter0Active() == 0 {
        crate::gl!(
            gSprites[task_get(taskId, tBirchSpriteId)]
                .oam
                .set_objMode(ST_OAM_OBJ_BLEND)
        );
        crate::gl!(
            gSprites[task_get(taskId, tLotadSpriteId)]
                .oam
                .set_objMode(ST_OAM_OBJ_BLEND)
        );
        NewGameBirchSpeech_StartFadeOutTarget1InTarget2(taskId, 2);
        NewGameBirchSpeech_StartFadePlatformIn(taskId, 1);
        task_set(taskId, tTimer, 64);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_SlidePlatformAway));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_SlidePlatformAway(taskId: u8) {
    if task_get(taskId, tBG1HOFS) != -60 {
        task_set(taskId, tBG1HOFS, task_get(taskId, tBG1HOFS) - 2);
        SetGpuReg(REG_OFFSET_BG1HOFS, task_get(taskId, tBG1HOFS) as u16);
    } else {
        task_set(taskId, tBG1HOFS, -60);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_StartPlayerFadeIn));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_StartPlayerFadeIn(taskId: u8) {
    if task_get(taskId, tIsDoneFadingSprites) != 0 {
        crate::gl!(gSprites[task_get(taskId, tBirchSpriteId)].set_invisible(TRUE as u16));
        crate::gl!(gSprites[task_get(taskId, tLotadSpriteId)].set_invisible(TRUE as u16));
        if task_get(taskId, tTimer) != 0 {
            task_set(taskId, tTimer, task_get(taskId, tTimer) - 1);
        } else {
            let spriteId: u8 = task_get(taskId, tBrendanSpriteId) as u8;
            crate::gl!(gSprites[spriteId].x = 180);
            crate::gl!(gSprites[spriteId].y = 60);
            crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
            crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_BLEND));
            task_set(taskId, tPlayerSpriteId, spriteId as i16);
            task_set(taskId, tPlayerGender, MALE as i16);
            NewGameBirchSpeech_StartFadeInTarget1OutTarget2(taskId, 2);
            NewGameBirchSpeech_StartFadePlatformOut(taskId, 1);
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_WaitForPlayerFadeIn));
        }
    }
}
pub(crate) fn Task_NewGameBirchSpeech_WaitForPlayerFadeIn(taskId: u8) {
    if task_get(taskId, tIsDoneFadingSprites) != 0 {
        crate::gl!(
            gSprites[task_get(taskId, tPlayerSpriteId)]
                .oam
                .set_objMode(ST_OAM_OBJ_NORMAL as u32)
        );
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_BoyOrGirl));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_BoyOrGirl(taskId: u8) {
    NewGameBirchSpeech_ClearWindow(0);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::label!(gText_Birch_BoyOrGirl),
    );
    AddTextPrinterForMessage(TRUE);
    task_set_func(taskId, Some(Task_NewGameBirchSpeech_WaitToShowGenderMenu));
}
pub(crate) fn Task_NewGameBirchSpeech_WaitToShowGenderMenu(taskId: u8) {
    if RunTextPrintersAndIsPrinter0Active() == 0 {
        NewGameBirchSpeech_ShowGenderMenu();
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_ChooseGender));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_ChooseGender(taskId: u8) {
    let gender: i32 = NewGameBirchSpeech_ProcessGenderMenuInput() as i32;
    match gender {
        0 => {
            PlaySE(SE_SELECT);
            crate::gl!((crate::save_blocks::save2()).playerGender = gender as u8);
            NewGameBirchSpeech_ClearGenderWindow(1, 1);
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_WhatsYourName));
        }
        1 => {
            PlaySE(SE_SELECT);
            crate::gl!((crate::save_blocks::save2()).playerGender = gender as u8);
            NewGameBirchSpeech_ClearGenderWindow(1, 1);
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_WhatsYourName));
        }
        _ => {}
    }
    let gender2: i32 = Menu_GetCursorPos() as i32;
    if gender2 != task_get(taskId, tPlayerGender) as i32 {
        task_set(taskId, tPlayerGender, gender2 as i16);
        crate::gl!(
            gSprites[task_get(taskId, tPlayerSpriteId)]
                .oam
                .set_objMode(ST_OAM_OBJ_BLEND)
        );
        NewGameBirchSpeech_StartFadeOutTarget1InTarget2(taskId, 0);
        task_set_func(
            taskId,
            Some(Task_NewGameBirchSpeech_SlideOutOldGenderSprite),
        );
    }
}
pub(crate) fn Task_NewGameBirchSpeech_SlideOutOldGenderSprite(taskId: u8) {
    let mut spriteId: u8 = task_get(taskId, tPlayerSpriteId) as u8;
    if task_get(taskId, tIsDoneFadingSprites) == 0 {
        crate::gl!(gSprites[spriteId].x += 4);
    } else {
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
        if task_get(taskId, tPlayerGender) != MALE as i16 {
            spriteId = task_get(taskId, tMaySpriteId) as u8;
        } else {
            spriteId = task_get(taskId, tBrendanSpriteId) as u8;
        }
        crate::gl!(gSprites[spriteId].x = DISPLAY_WIDTH as i16);
        crate::gl!(gSprites[spriteId].y = 60);
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
        task_set(taskId, tPlayerSpriteId, spriteId as i16);
        crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_BLEND));
        NewGameBirchSpeech_StartFadeInTarget1OutTarget2(taskId, 0);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_SlideInNewGenderSprite));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_SlideInNewGenderSprite(taskId: u8) {
    let spriteId: u8 = task_get(taskId, tPlayerSpriteId) as u8;
    if crate::gl!(gSprites[spriteId].x) > 180 {
        crate::gl!(gSprites[spriteId].x -= 4);
    } else {
        crate::gl!(gSprites[spriteId].x = 180);
        if task_get(taskId, tIsDoneFadingSprites) != 0 {
            crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_NORMAL as u32));
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_ChooseGender));
        }
    }
}
pub(crate) fn Task_NewGameBirchSpeech_WhatsYourName(taskId: u8) {
    NewGameBirchSpeech_ClearWindow(0);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::label!(gText_Birch_WhatsYourName),
    );
    AddTextPrinterForMessage(TRUE);
    task_set_func(
        taskId,
        Some(Task_NewGameBirchSpeech_WaitForWhatsYourNameToPrint),
    );
}
pub(crate) fn Task_NewGameBirchSpeech_WaitForWhatsYourNameToPrint(taskId: u8) {
    if RunTextPrintersAndIsPrinter0Active() == 0 {
        task_set_func(
            taskId,
            Some(Task_NewGameBirchSpeech_WaitPressBeforeNameChoice),
        );
    }
}
pub(crate) fn Task_NewGameBirchSpeech_WaitPressBeforeNameChoice(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_StartNamingScreen));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_StartNamingScreen(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeAllWindowBuffers();
        FreeAndDestroyMonPicSprite(task_get(taskId, tLotadSpriteId) as u16);
        NewGameBirchSpeech_SetDefaultPlayerName(rem_u32(
            Random() as u32,
            if 20 < 20 { 20 } else { 20 },
        ) as u8);
        DestroyTask(taskId);
        DoNamingScreen(
            NAMING_SCREEN_PLAYER,
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
            crate::gl!((crate::save_blocks::save2()).playerGender) as u16,
            0,
            0,
            Some(CB2_NewGameBirchSpeech_ReturnFromNamingScreen),
        );
    }
}
pub(crate) fn Task_NewGameBirchSpeech_SoItsPlayerName(taskId: u8) {
    NewGameBirchSpeech_ClearWindow(0);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::label!(gText_Birch_SoItsPlayer),
    );
    AddTextPrinterForMessage(TRUE);
    task_set_func(taskId, Some(Task_NewGameBirchSpeech_CreateNameYesNo));
}
pub(crate) fn Task_NewGameBirchSpeech_CreateNameYesNo(taskId: u8) {
    if RunTextPrintersAndIsPrinter0Active() == 0 {
        CreateYesNoMenuParameterized(2, 1, 0xF3, 0xDF, 2, 15);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_ProcessNameYesNoMenu));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_ProcessNameYesNoMenu(taskId: u8) {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        0 => {
            PlaySE(SE_SELECT);
            crate::gl!(
                gSprites[task_get(taskId, tPlayerSpriteId)]
                    .oam
                    .set_objMode(ST_OAM_OBJ_BLEND)
            );
            NewGameBirchSpeech_StartFadeOutTarget1InTarget2(taskId, 2);
            NewGameBirchSpeech_StartFadePlatformIn(taskId, 1);
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_SlidePlatformAway2));
        }
        MENU_B_PRESSED | 1 => {
            PlaySE(SE_SELECT);
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_BoyOrGirl));
        }
        _ => {}
    }
}
pub(crate) fn Task_NewGameBirchSpeech_SlidePlatformAway2(taskId: u8) {
    if task_get(taskId, tBG1HOFS) != 0 {
        task_set(taskId, tBG1HOFS, task_get(taskId, tBG1HOFS) + 2);
        SetGpuReg(REG_OFFSET_BG1HOFS, task_get(taskId, tBG1HOFS) as u16);
    } else {
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_ReshowBirchLotad));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_ReshowBirchLotad(taskId: u8) {
    let mut spriteId: u8 = 0;
    if task_get(taskId, tIsDoneFadingSprites) != 0 {
        crate::gl!(gSprites[task_get(taskId, tBrendanSpriteId)].set_invisible(TRUE as u16));
        crate::gl!(gSprites[task_get(taskId, tMaySpriteId)].set_invisible(TRUE as u16));
        spriteId = task_get(taskId, tBirchSpriteId) as u8;
        crate::gl!(gSprites[spriteId].x = 136);
        crate::gl!(gSprites[spriteId].y = 60);
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
        crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_BLEND));
        spriteId = task_get(taskId, tLotadSpriteId) as u8;
        crate::gl!(gSprites[spriteId].x = 100);
        crate::gl!(gSprites[spriteId].y = 75);
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
        crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_BLEND));
        NewGameBirchSpeech_StartFadeInTarget1OutTarget2(taskId, 2);
        NewGameBirchSpeech_StartFadePlatformOut(taskId, 1);
        NewGameBirchSpeech_ClearWindow(0);
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::label!(gText_Birch_YourePlayer),
        );
        AddTextPrinterForMessage(TRUE);
        task_set_func(
            taskId,
            Some(Task_NewGameBirchSpeech_WaitForSpriteFadeInAndTextPrinter),
        );
    }
}
pub(crate) fn Task_NewGameBirchSpeech_WaitForSpriteFadeInAndTextPrinter(taskId: u8) {
    if task_get(taskId, tIsDoneFadingSprites) != 0 {
        crate::gl!(
            gSprites[task_get(taskId, tBirchSpriteId)]
                .oam
                .set_objMode(ST_OAM_OBJ_NORMAL as u32)
        );
        crate::gl!(
            gSprites[task_get(taskId, tLotadSpriteId)]
                .oam
                .set_objMode(ST_OAM_OBJ_NORMAL as u32)
        );
        if RunTextPrintersAndIsPrinter0Active() == 0 {
            crate::gl!(
                gSprites[task_get(taskId, tBirchSpriteId)]
                    .oam
                    .set_objMode(ST_OAM_OBJ_BLEND)
            );
            crate::gl!(
                gSprites[task_get(taskId, tLotadSpriteId)]
                    .oam
                    .set_objMode(ST_OAM_OBJ_BLEND)
            );
            NewGameBirchSpeech_StartFadeOutTarget1InTarget2(taskId, 2);
            NewGameBirchSpeech_StartFadePlatformIn(taskId, 1);
            task_set(taskId, tTimer, 64);
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_AreYouReady));
        }
    }
}
pub(crate) fn Task_NewGameBirchSpeech_AreYouReady(taskId: u8) {
    let mut spriteId: u8 = 0;
    if task_get(taskId, tIsDoneFadingSprites) != 0 {
        crate::gl!(gSprites[task_get(taskId, tBirchSpriteId)].set_invisible(TRUE as u16));
        crate::gl!(gSprites[task_get(taskId, tLotadSpriteId)].set_invisible(TRUE as u16));
        if task_get(taskId, tTimer) != 0 {
            task_set(taskId, tTimer, task_get(taskId, tTimer) - 1);
            return;
        }
        if crate::gl!((crate::save_blocks::save2()).playerGender) != MALE {
            spriteId = task_get(taskId, tMaySpriteId) as u8;
        } else {
            spriteId = task_get(taskId, tBrendanSpriteId) as u8;
        }
        crate::gl!(gSprites[spriteId].x = 120);
        crate::gl!(gSprites[spriteId].y = 60);
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
        crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_BLEND));
        task_set(taskId, tPlayerSpriteId, spriteId as i16);
        NewGameBirchSpeech_StartFadeInTarget1OutTarget2(taskId, 2);
        NewGameBirchSpeech_StartFadePlatformOut(taskId, 1);
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::label!(gText_Birch_AreYouReady),
        );
        AddTextPrinterForMessage(TRUE);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_ShrinkPlayer));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_ShrinkPlayer(taskId: u8) {
    let mut spriteId: u8 = 0;
    if task_get(taskId, tIsDoneFadingSprites) != 0 {
        crate::gl!(
            gSprites[task_get(taskId, tPlayerSpriteId)]
                .oam
                .set_objMode(ST_OAM_OBJ_NORMAL as u32)
        );
        if RunTextPrintersAndIsPrinter0Active() == 0 {
            spriteId = task_get(taskId, tPlayerSpriteId) as u8;
            crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
            crate::gl!(
                gSprites[spriteId].affineAnims =
                    crate::global::Rom::of(&sSpriteAffineAnimTable_PlayerShrink[0])
            );
            InitSpriteAffineAnim(crate::gl!(&gSprites[spriteId]));
            StartSpriteAffineAnim(crate::gl!(&gSprites[spriteId]), 0);
            crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_MovePlayerDownWhileShrinking));
            BeginNormalPaletteFade(PALETTES_BG, 0, 0, 16, 0);
            FadeOutBGM(4);
            task_set_func(taskId, Some(Task_NewGameBirchSpeech_WaitForPlayerShrink));
        }
    }
}
pub(crate) fn Task_NewGameBirchSpeech_WaitForPlayerShrink(taskId: u8) {
    let spriteId: u8 = task_get(taskId, tPlayerSpriteId) as u8;
    if crate::gl!(gSprites[spriteId].affineAnimEnded()) != 0 {
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_FadePlayerToWhite));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_FadePlayerToWhite(taskId: u8) {
    let mut spriteId: u8 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        spriteId = task_get(taskId, tPlayerSpriteId) as u8;
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_Null));
        SetGpuReg(REG_OFFSET_DISPCNT, 4160);
        BeginNormalPaletteFade(PALETTES_OBJECTS, 0, 0, 16, 65535);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_Cleanup));
    }
}
pub(crate) fn Task_NewGameBirchSpeech_Cleanup(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeAllWindowBuffers();
        FreeAndDestroyMonPicSprite(task_get(taskId, tLotadSpriteId) as u16);
        ResetAllPicSprites();
        SetMainCallback2(Some(CB2_NewGame));
        DestroyTask(taskId);
    }
}
pub(crate) fn CB2_NewGameBirchSpeech_ReturnFromNamingScreen() {
    let mut spriteId: u8 = 0;
    ResetBgsAndClearDma3BusyFlags(0);
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    InitBgsFromTemplates(0, crate::global::Link::first(&sMainMenuBgTemplates), 2);
    InitBgFromTemplate(crate::global::Rom::of(&*sBirchBgTemplate).link().r());
    SetVBlankCallback(None);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    SetGpuReg(REG_OFFSET_BG2HOFS, 0);
    SetGpuReg(REG_OFFSET_BG2VOFS, 0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    SetGpuReg(REG_OFFSET_BG0HOFS, 0);
    SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(VRAM as u32);
                    dmaRegs.at(2).write_volatile(0x8100c000);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(OAM);
                    dmaRegs.at(2).write_volatile(0x85000100);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(PLTT);
                    dmaRegs.at(2).write_volatile(0x81000200);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    ResetPaletteFade();
    LZ77UnCompVram(crate::global::Link::first(&sBirchSpeechShadowGfx), {
        crate::global::Link::<u8>::video((VRAM as usize as *mut u8) as usize).cast()
    });
    LZ77UnCompVram(
        crate::global::Link::first(&sBirchSpeechBgMap),
        crate::global::Link::<u8>::vram(0x6003800),
    );
    LoadPalette(
        crate::global::Rom::of(&*sBirchSpeechBgPals).link().cast(),
        0,
        64,
    );
    LoadPalette(
        {
            crate::global::Rom::of(&sBirchSpeechBgGradientPal[1])
                .link()
                .cast()
        },
        1,
        16,
    );
    ResetTasks();
    let taskId: u8 = CreateTask(
        Some(Task_NewGameBirchSpeech_ReturnFromNamingScreenShowTextbox),
        0,
    );
    task_set(taskId, tTimer, 5);
    task_set(taskId, tBG1HOFS, -60);
    ScanlineEffect_Stop();
    ResetSpriteData();
    FreeAllSpritePalettes();
    ResetAllPicSprites();
    AddBirchSpeechObjects(taskId);
    if crate::gl!((crate::save_blocks::save2()).playerGender) != MALE {
        task_set(taskId, tPlayerGender, FEMALE as i16);
        spriteId = task_get(taskId, tMaySpriteId) as u8;
    } else {
        task_set(taskId, tPlayerGender, MALE as i16);
        spriteId = task_get(taskId, tBrendanSpriteId) as u8;
    }
    crate::gl!(gSprites[spriteId].x = 180);
    crate::gl!(gSprites[spriteId].y = 60);
    crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
    task_set(taskId, tPlayerSpriteId, spriteId as i16);
    SetGpuReg(REG_OFFSET_BG1HOFS, 65476);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    SetGpuReg(REG_OFFSET_WININ, 0);
    SetGpuReg(REG_OFFSET_WINOUT, 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    ShowBg(0);
    ShowBg(1);
    {
        let imeTemp: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        crate::global::Link::<u16>::io(0x4000200_).write_volatile(
            crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_VBLANK,
        );
        crate::global::Link::<u16>::io(67109384_).write_volatile(imeTemp);
    }
    SetVBlankCallback(Some(VBlankCB_MainMenu));
    SetMainCallback2(Some(CB2_MainMenu));
    InitWindows(crate::global::Rom::of(&sNewGameBirchSpeechTextWindows[0]));
    LoadMainMenuWindowFrameTiles(0, 0xF3);
    LoadMessageBoxGfx(0, BIRCH_DLG_BASE_TILE_NUM, 240);
    PutWindowTilemap(0);
    CopyWindowToVram(0, COPYWIN_FULL);
}
pub(crate) fn SpriteCB_Null(sprite: &crate::global::Global<Sprite>) {}
pub(crate) fn SpriteCB_MovePlayerDownWhileShrinking(sprite: &crate::global::Global<Sprite>) {
    let mut y: u32 = 0;
    y = ((crate::gl!(sprite.y) as u32) << 16) + crate::gl!(sprite.data[0]) as u32 + 0xC000;
    crate::gl!(sprite.y = (y >> 16) as i16);
    crate::gl!(sprite.data[0] = y as i16);
}
fn NewGameBirchSpeech_CreateLotadSprite(x: u8, y: u8) -> u8 {
    CreateMonPicSprite_Affine(
        SPECIES_LOTAD,
        SHINY_ODDS,
        0,
        MON_PIC_AFFINE_FRONT,
        x as i16,
        y as i16,
        14,
        TAG_NONE,
    ) as u8
}
fn AddBirchSpeechObjects(taskId: u8) {
    let birchSpriteId: u8 = AddNewGameBirchObject(0x88, 0x3C, 1);
    crate::gl!(gSprites[birchSpriteId].callback = Some(SpriteCB_Null));
    crate::gl!(gSprites[birchSpriteId].oam.set_priority(0));
    crate::gl!(gSprites[birchSpriteId].set_invisible(TRUE as u16));
    task_set(taskId, tBirchSpriteId, birchSpriteId as i16);
    let lotadSpriteId: u8 = NewGameBirchSpeech_CreateLotadSprite(100, 0x4B);
    crate::gl!(gSprites[lotadSpriteId].callback = Some(SpriteCB_Null));
    crate::gl!(gSprites[lotadSpriteId].oam.set_priority(0));
    crate::gl!(gSprites[lotadSpriteId].set_invisible(TRUE as u16));
    task_set(taskId, tLotadSpriteId, lotadSpriteId as i16);
    let brendanSpriteId: u8 = CreateTrainerSprite(
        FacilityClassToPicIndex(0x3c) as u8,
        120,
        60,
        0,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])),
    );
    crate::gl!(gSprites[brendanSpriteId].callback = Some(SpriteCB_Null));
    crate::gl!(gSprites[brendanSpriteId].set_invisible(TRUE as u16));
    crate::gl!(gSprites[brendanSpriteId].oam.set_priority(0));
    task_set(taskId, tBrendanSpriteId, brendanSpriteId as i16);
    let maySpriteId: u8 = CreateTrainerSprite(
        FacilityClassToPicIndex(FACILITY_CLASS_MAY) as u8,
        120,
        60,
        0,
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[2048])),
    );
    crate::gl!(gSprites[maySpriteId].callback = Some(SpriteCB_Null));
    crate::gl!(gSprites[maySpriteId].set_invisible(TRUE as u16));
    crate::gl!(gSprites[maySpriteId].oam.set_priority(0));
    task_set(taskId, tMaySpriteId, maySpriteId as i16);
}
pub(crate) fn Task_NewGameBirchSpeech_FadeOutTarget1InTarget2(taskId: u8) {
    let mut alphaCoeff2: i32 = 0;
    if task_get(taskId, tAlphaCoeff1) == 0 {
        crate::gl!(gTasks[task_get(taskId, tMainTask)].data[tIsDoneFadingSprites] = TRUE as i16);
        DestroyTask(taskId);
    } else if task_get(taskId, tDelayTimer) != 0 {
        task_set(taskId, tDelayTimer, task_get(taskId, tDelayTimer) - 1);
    } else {
        task_set(taskId, tDelayTimer, task_get(taskId, tDelay));
        task_set(taskId, tAlphaCoeff1, task_get(taskId, tAlphaCoeff1) - 1);
        task_set(taskId, tAlphaCoeff2, task_get(taskId, tAlphaCoeff2) + 1);
        alphaCoeff2 = (task_get(taskId, tAlphaCoeff2) as i32) << 8;
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            task_get(taskId, tAlphaCoeff1) as u16 + alphaCoeff2 as u16,
        );
    }
}
fn NewGameBirchSpeech_StartFadeOutTarget1InTarget2(taskId: u8, delay: u8) {
    SetGpuReg(REG_OFFSET_BLDCNT, 592);
    SetGpuReg(REG_OFFSET_BLDALPHA, 16);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    task_set(taskId, tIsDoneFadingSprites, 0);
    let taskId2: u8 = CreateTask(Some(Task_NewGameBirchSpeech_FadeOutTarget1InTarget2), 0);
    task_set(taskId2, tMainTask, taskId as i16);
    task_set(taskId2, tAlphaCoeff1, 16);
    task_set(taskId2, tAlphaCoeff2, 0);
    task_set(taskId2, tDelay, delay as i16);
    task_set(taskId2, tDelayTimer, delay as i16);
}
pub(crate) fn Task_NewGameBirchSpeech_FadeInTarget1OutTarget2(taskId: u8) {
    let mut alphaCoeff2: i32 = 0;
    if task_get(taskId, tAlphaCoeff1) == 16 {
        crate::gl!(gTasks[task_get(taskId, tMainTask)].data[tIsDoneFadingSprites] = TRUE as i16);
        DestroyTask(taskId);
    } else if task_get(taskId, tDelayTimer) != 0 {
        task_set(taskId, tDelayTimer, task_get(taskId, tDelayTimer) - 1);
    } else {
        task_set(taskId, tDelayTimer, task_get(taskId, tDelay));
        task_set(taskId, tAlphaCoeff1, task_get(taskId, tAlphaCoeff1) + 1);
        task_set(taskId, tAlphaCoeff2, task_get(taskId, tAlphaCoeff2) - 1);
        alphaCoeff2 = (task_get(taskId, tAlphaCoeff2) as i32) << 8;
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            task_get(taskId, tAlphaCoeff1) as u16 + alphaCoeff2 as u16,
        );
    }
}
fn NewGameBirchSpeech_StartFadeInTarget1OutTarget2(taskId: u8, delay: u8) {
    SetGpuReg(REG_OFFSET_BLDCNT, 592);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    task_set(taskId, tIsDoneFadingSprites, 0);
    let taskId2: u8 = CreateTask(Some(Task_NewGameBirchSpeech_FadeInTarget1OutTarget2), 0);
    task_set(taskId2, tMainTask, taskId as i16);
    task_set(taskId2, tAlphaCoeff1, 0);
    task_set(taskId2, tAlphaCoeff2, 16);
    task_set(taskId2, tDelay, delay as i16);
    task_set(taskId2, tDelayTimer, delay as i16);
}
pub(crate) fn Task_NewGameBirchSpeech_FadePlatformIn(taskId: u8) {
    if task_get(taskId, tDelayBefore) != 0 {
        task_set(taskId, tDelayBefore, task_get(taskId, tDelayBefore) - 1);
    } else if task_get(taskId, tPalIndex) == 8 {
        DestroyTask(taskId);
    } else if task_get(taskId, tDelayTimer) != 0 {
        task_set(taskId, tDelayTimer, task_get(taskId, tDelayTimer) - 1);
    } else {
        task_set(taskId, tDelayTimer, task_get(taskId, tDelay));
        task_set(taskId, tPalIndex, task_get(taskId, tPalIndex) + 1);
        LoadPalette(
            crate::global::Rom::of(&sBirchSpeechBgGradientPal[task_get(taskId, tPalIndex)])
                .link()
                .cast(),
            1,
            16,
        );
    }
}
fn NewGameBirchSpeech_StartFadePlatformIn(taskId: u8, delay: u8) {
    let taskId2: u8 = CreateTask(Some(Task_NewGameBirchSpeech_FadePlatformIn), 0);
    task_set(taskId2, tMainTask, taskId as i16);
    task_set(taskId2, tPalIndex, 0);
    task_set(taskId2, tDelayBefore, 8);
    task_set(taskId2, tDelay, delay as i16);
    task_set(taskId2, tDelayTimer, delay as i16);
}
pub(crate) fn Task_NewGameBirchSpeech_FadePlatformOut(taskId: u8) {
    if task_get(taskId, tDelayBefore) != 0 {
        task_set(taskId, tDelayBefore, task_get(taskId, tDelayBefore) - 1);
    } else if task_get(taskId, tPalIndex) == 0 {
        DestroyTask(taskId);
    } else if task_get(taskId, tDelayTimer) != 0 {
        task_set(taskId, tDelayTimer, task_get(taskId, tDelayTimer) - 1);
    } else {
        task_set(taskId, tDelayTimer, task_get(taskId, tDelay));
        task_set(taskId, tPalIndex, task_get(taskId, tPalIndex) - 1);
        LoadPalette(
            crate::global::Rom::of(&sBirchSpeechBgGradientPal[task_get(taskId, tPalIndex)])
                .link()
                .cast(),
            1,
            16,
        );
    }
}
fn NewGameBirchSpeech_StartFadePlatformOut(taskId: u8, delay: u8) {
    let taskId2: u8 = CreateTask(Some(Task_NewGameBirchSpeech_FadePlatformOut), 0);
    task_set(taskId2, tMainTask, taskId as i16);
    task_set(taskId2, tPalIndex, 8);
    task_set(taskId2, tDelayBefore, 8);
    task_set(taskId2, tDelay, delay as i16);
    task_set(taskId2, tDelayTimer, delay as i16);
}
fn NewGameBirchSpeech_ShowGenderMenu() {
    DrawMainMenuWindowBorder(
        crate::global::Rom::of(&sNewGameBirchSpeechTextWindows[1])
            .link()
            .r(),
        0xF3,
    );
    FillWindowPixelBuffer(1, 17);
    PrintMenuTable(1, 2, crate::global::Link::first(&sMenuActions_Gender));
    InitMenuInUpperLeftCornerNormal(1, 2, 0);
    PutWindowTilemap(1);
    CopyWindowToVram(1, COPYWIN_FULL);
}
fn NewGameBirchSpeech_ProcessGenderMenuInput() -> i8 {
    Menu_ProcessInputNoWrap()
}
fn NewGameBirchSpeech_SetDefaultPlayerName(nameId: u8) {
    let mut name: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
        name = sMalePresetNames[nameId];
    } else {
        name = sFemalePresetNames[nameId];
    }
    for i in 0..(PLAYER_NAME_LENGTH as u8) {
        crate::gl!((crate::save_blocks::save2()).playerName[i] = *name.at(i));
    }
    crate::gl!((crate::save_blocks::save2()).playerName[7] = EOS);
}
fn CreateMainMenuErrorWindow(str: crate::global::Link<u8>) {
    FillWindowPixelBuffer(7, 17);
    AddTextPrinterParameterized(7, FONT_NORMAL, str, 0, 1, 2, None);
    PutWindowTilemap(7);
    CopyWindowToVram(7, COPYWIN_GFX);
    DrawMainMenuWindowBorder(
        crate::global::Rom::of(&sWindowTemplates_MainMenu[7])
            .link()
            .r(),
        MAIN_MENU_BORDER_TILE,
    );
    SetGpuReg(REG_OFFSET_WIN0H, 2535);
    SetGpuReg(REG_OFFSET_WIN0V, 29087);
}
fn MainMenu_FormatSavegameText() {
    MainMenu_FormatSavegamePlayer();
    MainMenu_FormatSavegamePokedex();
    MainMenu_FormatSavegameTime();
    MainMenu_FormatSavegameBadges();
}
fn MainMenu_FormatSavegamePlayer() {
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_ContinueMenuPlayer),
    );
    AddTextPrinterParameterized3(
        2,
        FONT_NORMAL,
        0,
        17,
        crate::global::Link::first(&sTextColor_MenuInfo),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    AddTextPrinterParameterized3(
        2,
        FONT_NORMAL,
        GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
            100,
        ) as u8,
        17,
        crate::global::Link::first(&sTextColor_MenuInfo),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
}
fn MainMenu_FormatSavegameTime() {
    let mut str: CArray<u8, 32> = zeroed();
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_ContinueMenuTime),
    );
    AddTextPrinterParameterized3(
        2,
        FONT_NORMAL,
        0x6C,
        17,
        crate::global::Link::first(&sTextColor_MenuInfo),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    let mut ptr: crate::global::Loan<'_, u8> = ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut str),
        crate::gl!((crate::save_blocks::save2()).playTimeHours) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    *({
        let t1 = ptr;
        ptr = ptr.at(1);
        t1
    }) = CHAR_COLON;
    ConvertIntToDecimalStringN(
        ptr,
        crate::gl!((crate::save_blocks::save2()).playTimeMinutes) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    AddTextPrinterParameterized3(
        2,
        FONT_NORMAL,
        GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Loan::items(&mut str).rom(),
            0xD0,
        ) as u8,
        17,
        crate::global::Link::first(&sTextColor_MenuInfo),
        TEXT_SKIP_DRAW as i8,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
    );
}
fn MainMenu_FormatSavegamePokedex() {
    let mut str: CArray<u8, 32> = zeroed();
    let mut dexCount: u16 = 0;
    if FlagGet(FLAG_SYS_POKEDEX_GET) == TRUE {
        if IsNationalPokedexEnabled() != 0 {
            dexCount = GetNationalPokedexCount(FLAG_GET_CAUGHT);
        } else {
            dexCount = GetHoennPokedexCount(FLAG_GET_CAUGHT);
        }
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_ContinueMenuPokedex),
        );
        AddTextPrinterParameterized3(
            2,
            FONT_NORMAL,
            0,
            33,
            crate::global::Link::first(&sTextColor_MenuInfo),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::items(&mut str),
            dexCount as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            3,
        );
        AddTextPrinterParameterized3(
            2,
            FONT_NORMAL,
            GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::Loan::items(&mut str).rom(),
                100,
            ) as u8,
            33,
            crate::global::Link::first(&sTextColor_MenuInfo),
            TEXT_SKIP_DRAW as i8,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(str.as_mut_ptr())
            },
        );
    }
}
fn MainMenu_FormatSavegameBadges() {
    let mut str: CArray<u8, 32> = zeroed();
    let mut badgeCount: u8 = 0;
    for i in FLAG_BADGE01_GET..2159 {
        if FlagGet(i as u16) != 0 {
            badgeCount += 1;
        }
    }
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_ContinueMenuBadges),
    );
    AddTextPrinterParameterized3(
        2,
        FONT_NORMAL,
        0x6C,
        33,
        crate::global::Link::first(&sTextColor_MenuInfo),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut str),
        badgeCount as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        1,
    );
    AddTextPrinterParameterized3(
        2,
        FONT_NORMAL,
        GetStringRightAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Loan::items(&mut str).rom(),
            0xD0,
        ) as u8,
        33,
        crate::global::Link::first(&sTextColor_MenuInfo),
        TEXT_SKIP_DRAW as i8,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(str.as_mut_ptr())
        },
    );
}
fn LoadMainMenuWindowFrameTiles(bgId: u8, tileOffset: u16) {
    LoadBgTiles(
        bgId,
        {
            ((*GetWindowFrameTilesPal(crate::gl!(
                (crate::save_blocks::save2()).optionsWindowFrameType()
            ) as u8))
            .tiles)
                .rom()
                .cast()
        },
        0x120,
        tileOffset,
    );
    LoadPalette(
        {
            ((*GetWindowFrameTilesPal(crate::gl!(
                (crate::save_blocks::save2()).optionsWindowFrameType()
            ) as u8))
            .pal)
                .cast()
        },
        32,
        32,
    );
}
fn DrawMainMenuWindowBorder(template: &crate::global::Global<WindowTemplate>, baseTileNum: u16) {
    let r9: u16 = 1 + baseTileNum;
    let r10: u16 = 2 + baseTileNum;
    let sp18: u16 = 3 + baseTileNum;
    let spC: u16 = 5 + baseTileNum;
    let sp10: u16 = 6 + baseTileNum;
    let sp14: u16 = 7 + baseTileNum;
    let r6: u16 = 8 + baseTileNum;
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        baseTileNum,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop) - 1,
        1,
        1,
        2,
    );
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        r9,
        crate::gl!(template.tilemapLeft),
        crate::gl!(template.tilemapTop) - 1,
        crate::gl!(template.width),
        1,
        2,
    );
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        r10,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop) - 1,
        1,
        1,
        2,
    );
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        sp18,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop),
        1,
        crate::gl!(template.height),
        2,
    );
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        spC,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop),
        1,
        crate::gl!(template.height),
        2,
    );
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        sp10,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        1,
        1,
        2,
    );
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        sp14,
        crate::gl!(template.tilemapLeft),
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        crate::gl!(template.width),
        1,
        2,
    );
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        r6,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width),
        crate::gl!(template.tilemapTop) + crate::gl!(template.height),
        1,
        1,
        2,
    );
    CopyBgTilemapBufferToVram(crate::gl!(template.bg));
}
fn ClearMainMenuWindowTilemap(template: &crate::global::Global<WindowTemplate>) {
    FillBgTilemapBufferRect(
        crate::gl!(template.bg),
        0,
        crate::gl!(template.tilemapLeft) - 1,
        crate::gl!(template.tilemapTop) - 1,
        crate::gl!(template.tilemapLeft) + crate::gl!(template.width) + 1,
        crate::gl!(template.tilemapTop) + crate::gl!(template.height) + 1,
        2,
    );
    CopyBgTilemapBufferToVram(crate::gl!(template.bg));
}
pub(crate) fn NewGameBirchSpeech_ClearGenderWindowTilemap(
    bg: u8,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
    unused: u8,
) {
    FillBgTilemapBufferRect(bg, 0, x + 255, y + 255, width + 2, height + 2, 2);
}
fn NewGameBirchSpeech_ClearGenderWindow(windowId: u8, copyToVram: u8) {
    CallWindowFunction(windowId, Some(NewGameBirchSpeech_ClearGenderWindowTilemap));
    FillWindowPixelBuffer(windowId, 17);
    ClearWindowTilemap(windowId);
    if copyToVram == TRUE {
        CopyWindowToVram(windowId, COPYWIN_FULL);
    }
}
fn NewGameBirchSpeech_ClearWindow(windowId: u8) {
    let bgColor: u8 = GetFontAttribute(FONT_NORMAL, FONTATTR_COLOR_BACKGROUND);
    let maxCharWidth: u8 = GetFontAttribute(FONT_NORMAL, FONTATTR_MAX_LETTER_WIDTH);
    let maxCharHeight: u8 = GetFontAttribute(FONT_NORMAL, FONTATTR_MAX_LETTER_HEIGHT);
    let winWidth: u8 = GetWindowAttribute(windowId, WINDOW_WIDTH) as u8;
    let winHeight: u8 = GetWindowAttribute(windowId, WINDOW_HEIGHT) as u8;
    FillWindowPixelRect(
        windowId,
        bgColor,
        0,
        0,
        maxCharWidth as u16 * winWidth as u16,
        maxCharHeight as u16 * winHeight as u16,
    );
    CopyWindowToVram(windowId, COPYWIN_GFX);
}
pub(crate) fn NewGameBirchSpeech_WaitForThisIsPokemonText(
    printer: &crate::global::Global<TextPrinterTemplate>,
    renderCmd: u16,
) {
    if *crate::gl!(printer.currentChar).at(-2) == EXT_CTRL_CODE_PAUSE
        && sStartedPokeBallTask.get() == 0
    {
        sStartedPokeBallTask.set(TRUE);
        CreateTask(Some(Task_NewGameBirchSpeechSub_InitPokeBall), 0);
    }
}
pub fn CreateYesNoMenuParameterized(
    x: u8,
    y: u8,
    baseTileNum: u16,
    baseBlock: u16,
    yesNoPalNum: u8,
    winPalNum: u8,
) {
    let mut template: WindowTemplate =
        CreateWindowTemplate(0, x + 1, y + 1, 5, 4, winPalNum, baseBlock);
    CreateYesNoMenu(
        crate::global::lend(&mut template),
        baseTileNum,
        yesNoPalNum,
        0,
    );
}
fn NewGameBirchSpeech_ShowDialogueWindow(windowId: u8, copyToVram: u8) {
    CallWindowFunction(
        windowId,
        Some(NewGameBirchSpeech_CreateDialogueWindowBorder),
    );
    FillWindowPixelBuffer(windowId, 17);
    PutWindowTilemap(windowId);
    if copyToVram == TRUE {
        CopyWindowToVram(windowId, COPYWIN_FULL);
    }
}
pub(crate) fn NewGameBirchSpeech_CreateDialogueWindowBorder(
    bg: u8,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
    palNum: u8,
) {
    FillBgTilemapBufferRect(bg, 253, x - 2, y - 1, 1, 1, palNum);
    FillBgTilemapBufferRect(bg, 255, x - 1, y - 1, 1, 1, palNum);
    FillBgTilemapBufferRect(bg, 256, x, y - 1, width, 1, palNum);
    FillBgTilemapBufferRect(bg, 257, x + width - 1, y - 1, 1, 1, palNum);
    FillBgTilemapBufferRect(bg, 258, x + width, y - 1, 1, 1, palNum);
    FillBgTilemapBufferRect(bg, 259, x - 2, y, 1, 5, palNum);
    FillBgTilemapBufferRect(bg, 261, x - 1, y, width + 1, 5, palNum);
    FillBgTilemapBufferRect(bg, 262, x + width, y, 1, 5, palNum);
    FillBgTilemapBufferRect(bg, 2301, x - 2, y + height, 1, 1, palNum);
    FillBgTilemapBufferRect(bg, 2303, x - 1, y + height, 1, 1, palNum);
    FillBgTilemapBufferRect(bg, 2304, x, y + height, width - 1, 1, palNum);
    FillBgTilemapBufferRect(bg, 2305, x + width - 1, y + height, 1, 1, palNum);
    FillBgTilemapBufferRect(bg, 2306, x + width, y + height, 1, 1, palNum);
}
pub(crate) fn Task_NewGameBirchSpeech_ReturnFromNamingScreenShowTextbox(taskId: u8) {
    if ({
        let t1 = task_get(taskId, tTimer);
        task_set(taskId, tTimer, task_get(taskId, tTimer) - 1);
        t1
    }) <= 0
    {
        NewGameBirchSpeech_ShowDialogueWindow(0, 1);
        task_set_func(taskId, Some(Task_NewGameBirchSpeech_SoItsPlayerName));
    }
}
