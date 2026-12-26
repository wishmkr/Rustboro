//! Translated from `src/move_relearner.c` by tools/rustport/c2rs.py.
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
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::{ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005};
use crate::field_screen_effect::FieldCB_ContinueScriptHandleMusic;
use crate::gpu_regs::SetGpuReg;
use crate::list_menu::{
    AddScrollIndicatorArrowPair, DestroyListMenuTask, ListMenu_ProcessInput,
    ListMenuGetScrollAndRow, ListMenuInit, RemoveScrollIndicatorArrowPair,
    gMultiuseListMenuTemplate, gTempScrollArrowTemplate,
};
use crate::menu::{
    ClearScheduledBgCopiesToVram, DoScheduledBgTilemapCopiesToVram,
    Menu_ProcessInputNoWrapClearOnChoose, ScheduleBgCopyTilemapToVram,
};
use crate::menu_helpers::{GetLRKeysPressed, ResetAllBgsCoordinates, ResetVramOamAndBgCntRegs};
use crate::menu_specialized::{
    InitMoveRelearnerWindows, LoadMoveRelearnerMovesList, MoveRelearnerCreateYesNoMenu,
    MoveRelearnerPrintMessage, MoveRelearnerRunTextPrinters,
};
use crate::overworld::{CB2_ReturnToField, gFieldCallback};
use crate::palette::{
    BeginNormalPaletteFade, FillPalette, TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::pokemon::{
    GetMonData2, GetMonData3, GetMoveRelearnerMoves, GiveMoveToMon, RemoveMonPPBonus,
    SetMonMoveSlot, gPlayerParty, gPlayerPartyCount,
};
use crate::pokemon_summary_screen::ShowSelectMovePokemonSummaryScreen;
use crate::script::LockPlayerFieldControls;
use crate::sound::{IsFanfareTaskInactive, PlayFanfare, PlaySE};
use crate::sprite::CreateSprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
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
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopy_Nickname` with this module's view of its types.
#[inline]
fn StringCopy_Nickname<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy_Nickname(a0 as _, a1.rom().cast()).cast()
}
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
// Data tables (translate with cdata.py): sUI_Pal sUI_Tiles sHeartSpriteOamData sUnusedOam1 sUnusedOam2 sMoveRelearnerSpriteSheet sMoveRelearnerPalette sDisplayModeArrowsTemplate sMoveListScrollArrowsTemplate sHeartSprite_AppealEmptyFrame sHeartSprite_AppealFullFrame sHeartSprite_JamEmptyFrame sHeartSprite_JamFullFrame sHeartSpriteAnimationCommands sConstestMoveHeartSprite sMoveRelearnerMenuBackgroundTemplates

/// `__typeof__(*((__typeof__(sMoveRelearnerStruct))0))`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct typeof___sMoveRelearnerStruct_0_t {
    pub state: u8,
    pub heartSpriteIds: CArray<u8, 16>,
    pub movesToLearn: CArray<u16, 25>,
    pub partyMon: u8,
    pub moveSlot: u8,
    pub menuItems: CArray<ListMenuItem, 25>,
    pub numMenuChoices: u8,
    pub numToShowAtOnce: u8,
    pub moveListMenuTask: u8,
    pub moveListScrollArrowTask: u8,
    pub moveDisplayArrowTask: u8,
    pub scrollOffset: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for typeof___sMoveRelearnerStruct_0_t {}

unsafe impl Sync for typeof___sMoveRelearnerStruct_0_t {}

/// `__typeof__(sMoveRelearnerMenuState)`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sMoveRelearnerMenuState_t {
    pub listOffset: u16,
    pub listRow: u16,
    pub showContestInfo: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sMoveRelearnerMenuState_t {}

unsafe impl Sync for sMoveRelearnerMenuState_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<typeof___sMoveRelearnerStruct_0_t>() == 280);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, state) == 0);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, heartSpriteIds) == 1);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, movesToLearn) == 18);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, partyMon) == 68);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, moveSlot) == 69);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, menuItems) == 72);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, numMenuChoices) == 272);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, numToShowAtOnce) == 273);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, moveListMenuTask) == 274);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, moveListScrollArrowTask) == 275);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, moveDisplayArrowTask) == 276);
    assert!(offset_of!(typeof___sMoveRelearnerStruct_0_t, scrollOffset) == 278);
    assert!(size_of::<sMoveRelearnerMenuState_t>() == 8);
    assert!(offset_of!(sMoveRelearnerMenuState_t, listOffset) == 0);
    assert!(offset_of!(sMoveRelearnerMenuState_t, listRow) == 2);
    assert!(offset_of!(sMoveRelearnerMenuState_t, showContestInfo) == 4);
};

const MENU_STATE_CHOOSE_SETUP_STATE: u8 = 27;
const MENU_STATE_CONFIRM_DELETE_OLD_MOVE: u8 = 18;
const MENU_STATE_CONFIRM_STOP_TEACHING: u8 = 26;
const MENU_STATE_DOUBLE_FANFARE_FORGOT_MOVE: u8 = 30;
const MENU_STATE_FADE_AND_RETURN: u8 = 14;
const MENU_STATE_FADE_FROM_SUMMARY_SCREEN: u8 = 28;
const MENU_STATE_FADE_TO_BLACK: u8 = 0;
const MENU_STATE_GIVE_UP_CONFIRM: u8 = 13;
const MENU_STATE_IDLE_BATTLE_MODE: u8 = 4;
const MENU_STATE_IDLE_CONTEST_MODE: u8 = 6;
const MENU_STATE_PRINT_GIVE_UP_PROMPT: u8 = 12;
const MENU_STATE_PRINT_STOP_TEACHING: u8 = 24;
const MENU_STATE_PRINT_TEACH_MOVE_PROMPT: u8 = 8;
const MENU_STATE_PRINT_TEXT_THEN_FANFARE: u8 = 31;
const MENU_STATE_PRINT_TRYING_TO_LEARN_PROMPT: u8 = 16;
const MENU_STATE_PRINT_WHICH_MOVE_PROMPT: u8 = 19;
const MENU_STATE_RETURN_TO_FIELD: u8 = 15;
const MENU_STATE_SETUP_BATTLE_MODE: u8 = 3;
const MENU_STATE_SETUP_CONTEST_MODE: u8 = 5;
const MENU_STATE_SHOW_MOVE_SUMMARY_SCREEN: u8 = 20;
const MENU_STATE_TEACH_MOVE_CONFIRM: u8 = 9;
const MENU_STATE_TRY_OVERWRITE_MOVE: u8 = 29;
const MENU_STATE_UNREACHABLE: u8 = 2;
const MENU_STATE_WAIT_FOR_A_BUTTON: u8 = 33;
const MENU_STATE_WAIT_FOR_FADE: u8 = 1;
const MENU_STATE_WAIT_FOR_FANFARE: u8 = 32;
const MENU_STATE_WAIT_FOR_STOP_TEACHING: u8 = 25;
const MENU_STATE_WAIT_FOR_TRYING_TO_LEARN: u8 = 17;

static sConstestMoveHeartSprite: Table<SpriteTemplate> =
    Table((&raw const crate::data::move_relearner::sConstestMoveHeartSprite).cast());
static sDisplayModeArrowsTemplate: Table<ScrollArrowsTemplate> =
    Table((&raw const crate::data::move_relearner::sDisplayModeArrowsTemplate).cast());
static sMoveListScrollArrowsTemplate: Table<ScrollArrowsTemplate> =
    Table((&raw const crate::data::move_relearner::sMoveListScrollArrowsTemplate).cast());
static sMoveRelearnerMenuBackgroundTemplates: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::move_relearner::sMoveRelearnerMenuBackgroundTemplates).cast());
static sMoveRelearnerPalette: Table<SpritePalette> =
    Table((&raw const crate::data::move_relearner::sMoveRelearnerPalette).cast());
static sMoveRelearnerSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::move_relearner::sMoveRelearnerSpriteSheet).cast());

pub(crate) static sMoveRelearnerStruct: crate::global::Slot<typeof___sMoveRelearnerStruct_0_t> =
    crate::global::Slot::new();
pub(crate) static sMoveRelearnerMenuState: crate::global::Global<sMoveRelearnerMenuState_t> =
    crate::global::Global::new(zeroed());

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

pub(crate) fn VBlankCB_MoveRelearner() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
#[unsafe(no_mangle)]
pub fn TeachMoveRelearnerMove() {
    LockPlayerFieldControls();
    CreateTask(Some(Task_WaitForFadeOut), 10);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
}
pub(crate) fn Task_WaitForFadeOut(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetMainCallback2(Some(CB2_InitLearnMove));
        crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptHandleMusic));
        DestroyTask(taskId);
    }
}
pub(crate) fn CB2_InitLearnMove() {
    ResetSpriteData();
    FreeAllSpritePalettes();
    ResetTasks();
    ClearScheduledBgCopiesToVram();
    sMoveRelearnerStruct.alloc_zeroed(280);
    crate::gl!((sMoveRelearnerStruct.r()).partyMon = gSpecialVar_0x8004.get() as u8);
    SetVBlankCallback(Some(VBlankCB_MoveRelearner));
    InitMoveRelearnerBackgroundLayers();
    InitMoveRelearnerWindows(FALSE);
    crate::gl!(sMoveRelearnerMenuState.listOffset = 0);
    crate::gl!(sMoveRelearnerMenuState.listRow = 0);
    crate::gl!(sMoveRelearnerMenuState.showContestInfo = FALSE);
    CreateLearnableMovesList();
    LoadSpriteSheet(crate::global::Rom::of(&*sMoveRelearnerSpriteSheet).link());
    LoadSpritePalette(crate::global::Rom::of(&*sMoveRelearnerPalette).link());
    CreateUISprites();
    crate::gl!(
        (sMoveRelearnerStruct.r()).moveListMenuTask = ListMenuInit(
            crate::gl!(&gMultiuseListMenuTemplate),
            crate::gl!(sMoveRelearnerMenuState.listOffset),
            crate::gl!(sMoveRelearnerMenuState.listRow),
        )
    );
    SetBackdropFromColor(0);
    SetMainCallback2(Some(CB2_MoveRelearnerMain));
}
pub(crate) fn CB2_InitLearnMoveReturnFromSelectMove() {
    ResetSpriteData();
    FreeAllSpritePalettes();
    ResetTasks();
    ClearScheduledBgCopiesToVram();
    sMoveRelearnerStruct.alloc_zeroed(280);
    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_FADE_FROM_SUMMARY_SCREEN);
    crate::gl!((sMoveRelearnerStruct.r()).partyMon = gSpecialVar_0x8004.get() as u8);
    crate::gl!((sMoveRelearnerStruct.r()).moveSlot = gSpecialVar_0x8005.get() as u8);
    SetVBlankCallback(Some(VBlankCB_MoveRelearner));
    InitMoveRelearnerBackgroundLayers();
    InitMoveRelearnerWindows(crate::gl!(sMoveRelearnerMenuState.showContestInfo));
    CreateLearnableMovesList();
    LoadSpriteSheet(crate::global::Rom::of(&*sMoveRelearnerSpriteSheet).link());
    LoadSpritePalette(crate::global::Rom::of(&*sMoveRelearnerPalette).link());
    CreateUISprites();
    crate::gl!(
        (sMoveRelearnerStruct.r()).moveListMenuTask = ListMenuInit(
            crate::gl!(&gMultiuseListMenuTemplate),
            crate::gl!(sMoveRelearnerMenuState.listOffset),
            crate::gl!(sMoveRelearnerMenuState.listRow),
        )
    );
    SetBackdropFromColor(0);
    SetMainCallback2(Some(CB2_MoveRelearnerMain));
}
fn InitMoveRelearnerBackgroundLayers() {
    ResetVramOamAndBgCntRegs();
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(
        0,
        crate::global::Link::first(&sMoveRelearnerMenuBackgroundTemplates),
        2,
    );
    ResetAllBgsCoordinates();
    SetGpuReg(0x0, 4160);
    ShowBg(0);
    ShowBg(1);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
}
pub(crate) fn CB2_MoveRelearnerMain() {
    DoMoveRelearnerMain();
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
fn PrintMessageWithPlaceholders(src: crate::global::Loan<'_, u8>) {
    StringExpandPlaceholders(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), src);
    MoveRelearnerPrintMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
}
fn DoMoveRelearnerMain() {
    match crate::gl!((sMoveRelearnerStruct.r()).state) {
        MENU_STATE_FADE_TO_BLACK => {
            crate::gl!((sMoveRelearnerStruct.r()).state += 1);
            HideHeartSpritesAndShowTeachMoveText(FALSE);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
        }
        MENU_STATE_WAIT_FOR_FADE => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_IDLE_BATTLE_MODE);
            }
        }
        MENU_STATE_UNREACHABLE => {
            crate::gl!((sMoveRelearnerStruct.r()).state += 1);
        }
        MENU_STATE_SETUP_BATTLE_MODE => {
            HideHeartSpritesAndShowTeachMoveText(FALSE);
            crate::gl!((sMoveRelearnerStruct.r()).state += 1);
            AddScrollArrows();
        }
        MENU_STATE_IDLE_BATTLE_MODE => {
            HandleInput(FALSE);
        }
        MENU_STATE_SETUP_CONTEST_MODE => {
            ShowTeachMoveText(FALSE);
            crate::gl!((sMoveRelearnerStruct.r()).state += 1);
            AddScrollArrows();
        }
        MENU_STATE_IDLE_CONTEST_MODE => {
            HandleInput(TRUE);
        }
        MENU_STATE_PRINT_TEACH_MOVE_PROMPT => {
            if MoveRelearnerRunTextPrinters() == 0 {
                MoveRelearnerCreateYesNoMenu();
                crate::gl!((sMoveRelearnerStruct.r()).state += 1);
            }
        }
        MENU_STATE_TEACH_MOVE_CONFIRM => {
            let selection: i8 = Menu_ProcessInputNoWrapClearOnChoose();
            if selection == 0 {
                if GiveMoveToMon(
                    {
                        let gl_i0 = crate::gl!((sMoveRelearnerStruct.r()).partyMon);
                        crate::gl!(&gPlayerParty[gl_i0])
                    },
                    GetCurrentSelectedMove() as u16,
                ) != MON_HAS_MAX_MOVES
                {
                    PrintMessageWithPlaceholders(crate::global::Link::table(
                        &crate::data::strings::gText_MoveRelearnerPkmnLearnedMove,
                    ));
                    gSpecialVar_0x8004.set(TRUE as u16);
                    crate::gl!(
                        (sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_TEXT_THEN_FANFARE
                    );
                } else {
                    crate::gl!(
                        (sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_TRYING_TO_LEARN_PROMPT
                    );
                }
            } else if selection == MENU_B_PRESSED || selection == 1 {
                if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == FALSE {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_BATTLE_MODE);
                } else if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == TRUE {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_CONTEST_MODE);
                }
            }
        }
        MENU_STATE_PRINT_GIVE_UP_PROMPT => {
            if MoveRelearnerRunTextPrinters() == 0 {
                MoveRelearnerCreateYesNoMenu();
                crate::gl!((sMoveRelearnerStruct.r()).state += 1);
            }
        }
        MENU_STATE_GIVE_UP_CONFIRM => {
            let selection: i8 = Menu_ProcessInputNoWrapClearOnChoose();
            if selection == 0 {
                gSpecialVar_0x8004.set(FALSE as u16);
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_FADE_AND_RETURN);
            } else if selection == MENU_B_PRESSED || selection == 1 {
                if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == FALSE {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_BATTLE_MODE);
                } else if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == TRUE {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_CONTEST_MODE);
                }
            }
        }
        MENU_STATE_PRINT_TRYING_TO_LEARN_PROMPT => {
            PrintMessageWithPlaceholders(crate::global::Link::table(
                &crate::data::strings::gText_MoveRelearnerPkmnTryingToLearnMove,
            ));
            crate::gl!((sMoveRelearnerStruct.r()).state += 1);
        }
        MENU_STATE_WAIT_FOR_TRYING_TO_LEARN => {
            if MoveRelearnerRunTextPrinters() == 0 {
                MoveRelearnerCreateYesNoMenu();
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_CONFIRM_DELETE_OLD_MOVE);
            }
        }
        MENU_STATE_CONFIRM_DELETE_OLD_MOVE => {
            let selection: i8 = Menu_ProcessInputNoWrapClearOnChoose();
            if selection == 0 {
                PrintMessageWithPlaceholders(crate::global::Link::table(
                    &crate::data::strings::gText_MoveRelearnerWhichMoveToForget,
                ));
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_WHICH_MOVE_PROMPT);
            } else if selection == MENU_B_PRESSED || selection == 1 {
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_STOP_TEACHING);
            }
        }
        MENU_STATE_PRINT_STOP_TEACHING => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[GetCurrentSelectedMove()],
                ),
            );
            PrintMessageWithPlaceholders(crate::global::Link::table(
                &crate::data::strings::gText_MoveRelearnerStopTryingToTeachMove,
            ));
            crate::gl!((sMoveRelearnerStruct.r()).state += 1);
        }
        MENU_STATE_WAIT_FOR_STOP_TEACHING => {
            if MoveRelearnerRunTextPrinters() == 0 {
                MoveRelearnerCreateYesNoMenu();
                crate::gl!((sMoveRelearnerStruct.r()).state += 1);
            }
        }
        MENU_STATE_CONFIRM_STOP_TEACHING => {
            let selection: i8 = Menu_ProcessInputNoWrapClearOnChoose();
            if selection == 0 {
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_CHOOSE_SETUP_STATE);
            } else if selection == MENU_B_PRESSED || selection == 1 {
                if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == FALSE {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_BATTLE_MODE);
                } else if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == TRUE {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_CONTEST_MODE);
                }
                crate::gl!(
                    (sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_TRYING_TO_LEARN_PROMPT
                );
            }
        }
        MENU_STATE_CHOOSE_SETUP_STATE => {
            if MoveRelearnerRunTextPrinters() == 0 {
                FillWindowPixelBuffer(RELEARNERWIN_MSG, 0x11);
                if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == FALSE {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_BATTLE_MODE);
                } else if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == TRUE {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_CONTEST_MODE);
                }
            }
        }
        MENU_STATE_PRINT_WHICH_MOVE_PROMPT => {
            if MoveRelearnerRunTextPrinters() == 0 {
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SHOW_MOVE_SUMMARY_SCREEN);
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            }
        }
        MENU_STATE_SHOW_MOVE_SUMMARY_SCREEN => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                ShowSelectMovePokemonSummaryScreen(
                    crate::global::Loan::to(crate::gl!(&gPlayerParty[0])),
                    crate::gl!((sMoveRelearnerStruct.r()).partyMon),
                    gPlayerPartyCount.get() - 1,
                    Some(CB2_InitLearnMoveReturnFromSelectMove),
                    GetCurrentSelectedMove() as u16,
                );
                FreeMoveRelearnerResources();
            }
        }
        21 => {
            if MoveRelearnerRunTextPrinters() == 0 {
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_FADE_AND_RETURN);
            }
        }
        22 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
        }
        MENU_STATE_FADE_AND_RETURN => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sMoveRelearnerStruct.r()).state += 1);
        }
        MENU_STATE_RETURN_TO_FIELD => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                FreeMoveRelearnerResources();
                SetMainCallback2(Some(CB2_ReturnToField));
            }
        }
        MENU_STATE_FADE_FROM_SUMMARY_SCREEN => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!((sMoveRelearnerStruct.r()).state += 1);
            if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == FALSE {
                HideHeartSpritesAndShowTeachMoveText(TRUE);
            } else if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == TRUE {
                ShowTeachMoveText(TRUE);
            }
            RemoveScrollArrows();
            CopyWindowToVram(RELEARNERWIN_MSG, COPYWIN_GFX);
        }
        MENU_STATE_TRY_OVERWRITE_MOVE => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                if crate::gl!((sMoveRelearnerStruct.r()).moveSlot) == MAX_MON_MOVES as u8 {
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_STOP_TEACHING);
                } else {
                    let r#move: u16 = GetMonData2(
                        {
                            let gl_i1 = crate::gl!((sMoveRelearnerStruct.r()).partyMon);
                            crate::gl!(&gPlayerParty[gl_i1])
                        },
                        MON_DATA_MOVE1 + crate::gl!((sMoveRelearnerStruct.r()).moveSlot) as i32,
                    ) as u16;
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                        crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                                &crate::data::data_tables::gMoveNames,
                            ))[r#move],
                        ),
                    );
                    RemoveMonPPBonus(
                        {
                            let gl_i2 = crate::gl!((sMoveRelearnerStruct.r()).partyMon);
                            crate::gl!(&gPlayerParty[gl_i2])
                        },
                        crate::gl!((sMoveRelearnerStruct.r()).moveSlot),
                    );
                    SetMonMoveSlot(
                        {
                            let gl_i3 = crate::gl!((sMoveRelearnerStruct.r()).partyMon);
                            crate::gl!(&gPlayerParty[gl_i3])
                        },
                        GetCurrentSelectedMove() as u16,
                        crate::gl!((sMoveRelearnerStruct.r()).moveSlot),
                    );
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                                &crate::data::data_tables::gMoveNames,
                            ))[GetCurrentSelectedMove()],
                        ),
                    );
                    PrintMessageWithPlaceholders(crate::global::Link::table(
                        &crate::data::strings::gText_MoveRelearnerAndPoof,
                    ));
                    crate::gl!(
                        (sMoveRelearnerStruct.r()).state = MENU_STATE_DOUBLE_FANFARE_FORGOT_MOVE
                    );
                    gSpecialVar_0x8004.set(TRUE as u16);
                }
            }
        }
        MENU_STATE_DOUBLE_FANFARE_FORGOT_MOVE => {
            if MoveRelearnerRunTextPrinters() == 0 {
                PrintMessageWithPlaceholders(crate::global::Link::table(
                    &crate::data::strings::gText_MoveRelearnerPkmnForgotMoveAndLearnedNew,
                ));
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_TEXT_THEN_FANFARE);
                PlayFanfare(MUS_LEVEL_UP);
            }
        }
        MENU_STATE_PRINT_TEXT_THEN_FANFARE => {
            if MoveRelearnerRunTextPrinters() == 0 {
                PlayFanfare(MUS_LEVEL_UP);
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_WAIT_FOR_FANFARE);
            }
        }
        MENU_STATE_WAIT_FOR_FANFARE => {
            if IsFanfareTaskInactive() != 0 {
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_WAIT_FOR_A_BUTTON);
            }
        }
        MENU_STATE_WAIT_FOR_A_BUTTON if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 => {
            PlaySE(SE_SELECT);
            crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_FADE_AND_RETURN);
        }
        _ => {}
    }
}
fn FreeMoveRelearnerResources() {
    RemoveScrollArrows();
    DestroyListMenuTask(
        crate::gl!((sMoveRelearnerStruct.r()).moveListMenuTask),
        crate::global::Loan::to(crate::gl!(&sMoveRelearnerMenuState.listOffset)),
        crate::global::Loan::to(crate::gl!(&sMoveRelearnerMenuState.listRow)),
    );
    FreeAllWindowBuffers();
    Free(sMoveRelearnerStruct.link().cast());
    sMoveRelearnerStruct.clear();
    ResetSpriteData();
    FreeAllSpritePalettes();
}
fn HideHeartSpritesAndShowTeachMoveText(onlyHideSprites: u8) {
    for i in 0..16i32 {
        crate::gl!(
            gSprites[crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i])]
                .set_invisible(TRUE as u16)
        );
    }
    if onlyHideSprites == 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_TeachWhichMoveToPkmn),
        );
        FillWindowPixelBuffer(RELEARNERWIN_MSG, 0x11);
        AddTextPrinterParameterized(
            RELEARNERWIN_MSG,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            0,
            1,
            0,
            None,
        );
    }
}
pub(crate) fn HandleInput(showContest: u8) {
    let itemId: i32 =
        ListMenu_ProcessInput(crate::gl!((sMoveRelearnerStruct.r()).moveListMenuTask));
    ListMenuGetScrollAndRow(
        crate::gl!((sMoveRelearnerStruct.r()).moveListMenuTask),
        crate::global::Loan::to(crate::gl!(&sMoveRelearnerMenuState.listOffset)),
        crate::global::Loan::to(crate::gl!(&sMoveRelearnerMenuState.listRow)),
    );
    'l1: {
        match itemId {
            LIST_NOTHING_CHOSEN => {
                if crate::gl!(gMain.newKeys) as i32 & 48 == 0 && GetLRKeysPressed() == 0 {
                    break 'l1;
                }
                PlaySE(SE_SELECT);
                if showContest == FALSE {
                    PutWindowTilemap(RELEARNERWIN_DESC_CONTEST);
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_CONTEST_MODE);
                    crate::gl!(sMoveRelearnerMenuState.showContestInfo = TRUE);
                } else {
                    PutWindowTilemap(RELEARNERWIN_DESC_BATTLE);
                    crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_SETUP_BATTLE_MODE);
                    crate::gl!(sMoveRelearnerMenuState.showContestInfo = FALSE);
                }
                ScheduleBgCopyTilemapToVram(1);
                MoveRelearnerShowHideHearts(GetCurrentSelectedMove());
            }
            LIST_CANCEL => {
                PlaySE(SE_SELECT);
                RemoveScrollArrows();
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_GIVE_UP_PROMPT);
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_MoveRelearnerGiveUp),
                );
                MoveRelearnerPrintMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
            }
            _ => {
                PlaySE(SE_SELECT);
                RemoveScrollArrows();
                crate::gl!((sMoveRelearnerStruct.r()).state = MENU_STATE_PRINT_TEACH_MOVE_PROMPT);
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                            &crate::data::data_tables::gMoveNames,
                        ))[itemId],
                    ),
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(
                        &crate::data::strings::gText_MoveRelearnerTeachMoveConfirm,
                    ),
                );
                MoveRelearnerPrintMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
            }
        }
    }
}
fn GetCurrentSelectedMove() -> i32 {
    crate::gl!(
        (sMoveRelearnerStruct.r()).menuItems[crate::gl!(sMoveRelearnerMenuState.listRow) as i32
            + crate::gl!(sMoveRelearnerMenuState.listOffset) as i32]
            .id
    )
}
fn ShowTeachMoveText(shouldDoNothingInstead: u8) {
    if shouldDoNothingInstead == FALSE {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_TeachWhichMoveToPkmn),
        );
        FillWindowPixelBuffer(RELEARNERWIN_MSG, 0x11);
        AddTextPrinterParameterized(
            RELEARNERWIN_MSG,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            0,
            1,
            0,
            None,
        );
    }
}
fn CreateUISprites() {
    crate::gl!((sMoveRelearnerStruct.r()).moveDisplayArrowTask = TASK_NONE);
    crate::gl!((sMoveRelearnerStruct.r()).moveListScrollArrowTask = TASK_NONE);
    AddScrollArrows();
    for i in 0..8i32 {
        crate::gl!(
            (sMoveRelearnerStruct.r()).heartSpriteIds[i] = CreateSprite(
                crate::global::Rom::of(&*sConstestMoveHeartSprite),
                (i as i16 - (i / 4) as i16 * 4) * 8 + 104,
                (i / 4) as i16 * 8 + 36,
                0,
            )
        );
    }
    let mut i: i32 = 0;
    while i < 8 {
        crate::gl!(
            (sMoveRelearnerStruct.r()).heartSpriteIds[i + 8] = CreateSprite(
                crate::global::Rom::of(&*sConstestMoveHeartSprite),
                (i as i16 - (i / 4) as i16 * 4) * 8 + 104,
                (i / 4) as i16 * 8 + 52,
                0,
            )
        );
        StartSpriteAnim(
            {
                let gl_i4 = crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i + 8]);
                crate::gl!(&gSprites[gl_i4])
            },
            2,
        );
        i += 1;
    }
    for i in 0..16i32 {
        crate::gl!(
            gSprites[crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i])]
                .set_invisible(TRUE as u16)
        );
    }
}
pub(crate) fn AddScrollArrows() {
    if crate::gl!((sMoveRelearnerStruct.r()).moveDisplayArrowTask) == TASK_NONE {
        crate::gl!(
            (sMoveRelearnerStruct.r()).moveDisplayArrowTask = AddScrollIndicatorArrowPair(
                crate::global::Rom::of(&*sDisplayModeArrowsTemplate)
                    .link()
                    .r(),
                crate::global::Loan::to(crate::gl!(&(sMoveRelearnerStruct.r()).scrollOffset)),
            )
        );
    }
    if crate::gl!((sMoveRelearnerStruct.r()).moveListScrollArrowTask) == TASK_NONE {
        crate::gl!(gTempScrollArrowTemplate = *sMoveListScrollArrowsTemplate);
        crate::gl!(
            gTempScrollArrowTemplate.fullyDownThreshold =
                crate::gl!((sMoveRelearnerStruct.r()).numMenuChoices) as u16
                    - crate::gl!((sMoveRelearnerStruct.r()).numToShowAtOnce) as u16
        );
        crate::gl!(
            (sMoveRelearnerStruct.r()).moveListScrollArrowTask = AddScrollIndicatorArrowPair(
                crate::gl!(&gTempScrollArrowTemplate),
                crate::global::Loan::to(crate::gl!(&sMoveRelearnerMenuState.listOffset)),
            )
        );
    }
}
fn RemoveScrollArrows() {
    if crate::gl!((sMoveRelearnerStruct.r()).moveDisplayArrowTask) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!((sMoveRelearnerStruct.r()).moveDisplayArrowTask));
        crate::gl!((sMoveRelearnerStruct.r()).moveDisplayArrowTask = TASK_NONE);
    }
    if crate::gl!((sMoveRelearnerStruct.r()).moveListScrollArrowTask) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!(
            (sMoveRelearnerStruct.r()).moveListScrollArrowTask
        ));
        crate::gl!((sMoveRelearnerStruct.r()).moveListScrollArrowTask = TASK_NONE);
    }
}
fn CreateLearnableMovesList() {
    let mut nickname: CArray<u8, 11> = zeroed();
    crate::gl!(
        (sMoveRelearnerStruct.r()).numMenuChoices = GetMoveRelearnerMoves(
            {
                let gl_i5 = crate::gl!((sMoveRelearnerStruct.r()).partyMon);
                crate::gl!(&gPlayerParty[gl_i5])
            },
            crate::global::Loan::to(crate::gl!(&(sMoveRelearnerStruct.r()).movesToLearn[0])),
        )
    );
    let mut i: i32 = 0;
    while i < crate::gl!((sMoveRelearnerStruct.r()).numMenuChoices) as i32 {
        crate::gl!(
            (sMoveRelearnerStruct.r()).menuItems[i].name = crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames
                ))[crate::gl!((sMoveRelearnerStruct.r()).movesToLearn[i])]
            )
        );
        crate::gl!(
            (sMoveRelearnerStruct.r()).menuItems[i].id =
                crate::gl!((sMoveRelearnerStruct.r()).movesToLearn[i]) as i32
        );
        i += 1;
    }
    GetMonData3(
        {
            let gl_i6 = crate::gl!((sMoveRelearnerStruct.r()).partyMon);
            crate::gl!(&gPlayerParty[gl_i6])
        },
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut nickname),
    );
    StringCopy_Nickname(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::items(&mut nickname),
    );
    crate::gl!(
        (sMoveRelearnerStruct.r()).menuItems
            [crate::gl!((sMoveRelearnerStruct.r()).numMenuChoices)]
        .name = crate::global::Link::table(&crate::data::strings::gText_Cancel)
    );
    crate::gl!(
        (sMoveRelearnerStruct.r()).menuItems
            [crate::gl!((sMoveRelearnerStruct.r()).numMenuChoices)]
        .id = LIST_CANCEL
    );
    crate::gl!((sMoveRelearnerStruct.r()).numMenuChoices += 1);
    crate::gl!(
        (sMoveRelearnerStruct.r()).numToShowAtOnce = LoadMoveRelearnerMovesList(
            crate::gl!(&(sMoveRelearnerStruct.r()).menuItems[0]),
            crate::gl!((sMoveRelearnerStruct.r()).numMenuChoices) as u16,
        )
    );
}
pub fn MoveRelearnerShowHideHearts(r#move: i32) {
    let mut numHearts: u16 = 0;
    if crate::gl!(sMoveRelearnerMenuState.showContestInfo) == 0 || r#move == LIST_CANCEL {
        for i in 0..16u16 {
            crate::gl!(
                gSprites[crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i])]
                    .set_invisible(TRUE as u16)
            );
        }
    } else {
        numHearts = ((*crate::c::view::<CArray<ContestEffect, 0>, _>(
            &crate::data::contest_effect::gContestEffects,
        ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[r#move]
            .effect]
            .appeal as i32
            / 10) as u8 as u16;
        if numHearts == 0xFF {
            numHearts = 0;
        }
        for i in 0..8u16 {
            if i < numHearts {
                StartSpriteAnim(
                    {
                        let gl_i7 = crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i]);
                        crate::gl!(&gSprites[gl_i7])
                    },
                    1,
                );
            } else {
                StartSpriteAnim(
                    {
                        let gl_i8 = crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i]);
                        crate::gl!(&gSprites[gl_i8])
                    },
                    0,
                );
            }
            crate::gl!(
                gSprites[crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i])]
                    .set_invisible(FALSE as u16)
            );
        }
        numHearts = ((*crate::c::view::<CArray<ContestEffect, 0>, _>(
            &crate::data::contest_effect::gContestEffects,
        ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[r#move]
            .effect]
            .jam as i32
            / 10) as u8 as u16;
        if numHearts == 0xFF {
            numHearts = 0;
        }
        for i in 0..8u16 {
            if i < numHearts {
                StartSpriteAnim(
                    {
                        let gl_i9 =
                            crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i as i32 + 8]);
                        crate::gl!(&gSprites[gl_i9])
                    },
                    3,
                );
            } else {
                StartSpriteAnim(
                    {
                        let gl_i10 =
                            crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i as i32 + 8]);
                        crate::gl!(&gSprites[gl_i10])
                    },
                    2,
                );
            }
            crate::gl!(
                gSprites[crate::gl!((sMoveRelearnerStruct.r()).heartSpriteIds[i as i32 + 8])]
                    .set_invisible(FALSE as u16)
            );
        }
    }
}
pub(crate) fn SetBackdropFromColor(color: u16) {
    FillPalette(color, 0, 2);
}
