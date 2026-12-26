//! Translated from `src/scrcmd.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    unused_variables
)]

use crate::battle_setup::{
    BattleSetup_ConfigureTrainerBattle, BattleSetup_GetScriptAddrAfterBattle,
    BattleSetup_GetTrainerPostBattleScript, BattleSetup_StartScriptedWildBattle,
    BattleSetup_StartTrainerBattle, ClearTrainerFlag, HasTrainerBeenFought, SetTrainerFlag,
};
use crate::berry::PlantBerryTree;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::clock::DoTimeBasedEvents;
use crate::coins::{
    AddCoins, GetCoins, HideCoinsWindow, PrintCoinsString, RemoveCoins, ShowCoinsWindow,
};
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::gSpecialVar_ContestCategory;
use crate::contest_painting::SetContestWinnerForPainting;
use crate::contest_util::{
    ContestLinkTransfer, ShowContestPainting, ShowContestResults, StartContest,
};
use crate::decoration_inventory::{
    CheckHasDecoration, DecorationAdd, DecorationCheckSpace, DecorationRemove,
};
use crate::event_data::{FlagClear, FlagGet, FlagSet, GetVarPointer, VarGet};
use crate::event_object_lock::{
    FreezeForApproachingTrainers, FreezeObjects_WaitForPlayer,
    FreezeObjects_WaitForPlayerAndSelected, IsFreezeObjectAndPlayerFinished,
    IsFreezePlayerFinished, IsFreezeSelectedObjectAndPlayerFinished,
};
use crate::event_object_movement::{
    CreateVirtualObject, GetObjectEventIdByLocalIdAndMap, ObjectEventClearHeldMovementIfFinished,
    ObjectEventFaceOppositeDirection, ObjectEventTurnByLocalIdAndMap,
    RemoveObjectEventByLocalIdAndMap, ResetObjectSubpriority, SetObjectInvisibility,
    SetObjectSubpriority, TryMoveObjectEventToMapCoords, TryOverrideObjectEventTemplateCoords,
    TrySpawnObjectEvent, TurnVirtualObject, UnfreezeObjectEvents,
};
use crate::field_control_avatar::gSelectedObjectEvent;
use crate::field_door::{
    FieldAnimateDoorClose, FieldAnimateDoorOpen, FieldIsDoorAnimationRunning, FieldSetDoorClosed,
    FieldSetDoorOpened, GetDoorSoundEffect,
};
use crate::field_effect::{FieldEffectActiveListContains, FieldEffectStart, gFieldEffectArguments};
use crate::field_message_box::{HideFieldMessageBox, IsFieldMessageBoxHidden};
use crate::field_message_box::{
    ShowFieldAutoScrollMessage, ShowFieldMessage, ShowPokenavFieldMessage,
};
use crate::field_player_avatar::{
    GetPlayerFacingDirection, PlayerGetDestCoords, SetSpinStartFacingDir, gObjectEvents,
};
use crate::field_screen_effect::{
    AnimateFlash, DoDiveWarp, DoDoorWarp, DoFallWarp, DoMossdeepGymWarp, DoSpinEnterWarp,
    DoTeleportTileWarp, DoWarp, DoWhiteFadeWarp,
};
use crate::field_specials::GetLeadMonIndex;
use crate::field_tasks::ActivatePerStepCallback;
use crate::field_weather::FadeScreen;
use crate::field_weather_effect::{
    DoCurrentWeather, SetSavedWeather, SetSavedWeatherFromCurrMapHeader,
};
use crate::fieldmap::MapGridSetMetatileIdAt;
use crate::item::{
    AddBagItem, AddPCItem, CheckBagHasItem, CheckBagHasSpace, CheckPCHasItem, CopyItemName,
    CopyItemNameHandlePlural, GetPocketByItemId, RemoveBagItem,
};
use crate::lilycove_lady::BufferContestName;
use crate::menu::{
    ClearStdWindowAndFrame, CreateWindowTemplate, DrawDialogueFrame, DrawStdWindowFrame,
    LoadMessageBoxAndBorderGfx,
};
use crate::money::{
    AddMoney, ChangeAmountInMoneyBox, DrawMoneyBox, GetMoney, HideMoneyBox, IsEnoughMoney,
    RemoveMoney,
};
use crate::mystery_event_script::SetMysteryEventScriptStatus;
use crate::overworld::{
    CB2_ReturnToFieldContinueScriptPlayMapMusic, IncrementGameStat, IsOverworldLinkActive,
    Overworld_ChangeMusicTo, Overworld_ChangeMusicToDefault, Overworld_SetSavedMusic,
    ResetInitialPlayerAvatarState, SetCurrentMapLayout, SetDynamicWarpWithCoords, SetEscapeWarp,
    SetFixedDiveWarp, SetFixedHoleWarp, SetFlashLevel, SetLastHealLocationWarp,
    SetObjEventTemplateCoords, SetObjEventTemplateMovementType, SetWarpDestination,
    SetWarpDestinationToFixedHoleWarp,
};
use crate::palette::gPaletteFade;
use crate::palette::{gPaletteDecompressionBuffer, gPlttBufferUnfaded};
use crate::party_menu::{ChooseContestMon, MonKnowsMove};
use crate::pokemon::{
    CalculatePlayerPartyCount, GetMonData2, GetMonData3, GetTrainerClassNameFromId,
    GetTrainerNameFromId, SetMonData, gPlayerParty,
};
use crate::pokemon_storage_system::GetBoxNamePtr;
use crate::random::Random;
use crate::rotating_tile_puzzle::{
    FreeRotatingTilePuzzle, InitRotatingTilePuzzle, MoveRotatingTileObjects,
    TurnRotatingTileObjects,
};
use crate::rtc::{RtcCalcLocalTime, RtcInitLocalTimeOffset, gLocalTime};
use crate::script::{ClearRamScript, GetSavedRamScriptIfValid, ScriptContext_Stop};
use crate::script_menu::{
    ScriptMenu_Multichoice, ScriptMenu_MultichoiceGrid, ScriptMenu_MultichoiceWithDefault,
    ScriptMenu_ShowPokemonPic, ScriptMenu_YesNo,
};
use crate::script_movement::ScriptMovement_StartObjectMovementScript;
use crate::script_movement::{
    ScriptMovement_IsObjectMovementFinished, ScriptMovement_UnfreezeObjectEvents,
};
use crate::script_pokemon_util::{
    CreateScriptedWildMon, ScriptGiveEgg, ScriptGiveMon, ScriptSetMonMoveSlot,
};
use crate::shop::{CreateDecorationShop1Menu, CreateDecorationShop2Menu, CreatePokemartMenu};
use crate::slot_machine::PlaySlotMachine;
use crate::sound::{
    FadeInBGM, FadeOutBGMTemporarily, IsBGMPausedOrStopped, IsCryFinished, IsFanfareTaskInactive,
    IsSEPlaying, PlayCry_Script, PlayFanfare, PlayNewMapMusic, PlaySE,
};
use crate::string_util::StringGet_Nickname;
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy, StringExpandPlaceholders};
use crate::text::GetStringWidth;
use crate::text_window::LoadUserWindowBorderGfx;
use crate::trainer_see::GetCurrentApproachingTrainerObjectEventId;
use crate::tv::{CountDigits, IsPokeNewsActive};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ScriptCall` with this module's view of its types.
#[inline]
fn ScriptCall(a0: crate::global::Ref<ScriptContext>, a1: crate::global::Link<u8>) {
    {
        crate::script::ScriptCall(crate::global::Loan::to(a0).cast(), a1.rom().cast());
    }
}
/// `ScriptJump` with this module's view of its types.
#[inline]
fn ScriptJump(a0: crate::global::Ref<ScriptContext>, a1: crate::global::Link<u8>) {
    {
        crate::script::ScriptJump(crate::global::Loan::to(a0).cast(), a1.rom().cast());
    }
}
/// `ScriptReadHalfword` with this module's view of its types.
#[inline]
fn ScriptReadHalfword(a0: crate::global::Ref<ScriptContext>) -> u16 {
    crate::script::ScriptReadHalfword(crate::global::Loan::to(a0).cast())
}
/// `ScriptReadWord` with this module's view of its types.
#[inline]
fn ScriptReadWord(a0: crate::global::Ref<ScriptContext>) -> u32 {
    crate::script::ScriptReadWord(crate::global::Loan::to(a0).cast())
}
/// The command's next operand, the address of what it works on.
#[inline]
fn ScriptReadLink<T: crate::c::AnyBits>(
    ctx: crate::global::Ref<ScriptContext>,
) -> crate::global::Link<T> {
    // SAFETY: as for `Script`: where a command expects an address, the
    // game's scripts have one of a script, a text or a variable.
    unsafe { crate::global::Link::new(ScriptReadWord(ctx) as usize as *mut T) }
}
/// `ScriptReturn` with this module's view of its types.
#[inline]
fn ScriptReturn(a0: crate::global::Ref<ScriptContext>) {
    crate::script::ScriptReturn(crate::global::Loan::to(a0).cast());
}
/// `SetupNativeScript` with this module's view of its types.
#[inline]
fn SetupNativeScript(a0: crate::global::Loan<'_, ScriptContext>, a1: Option<fn() -> u8>) {
    crate::script::SetupNativeScript(a0.cast(), a1);
}
/// `StopScript` with this module's view of its types.
#[inline]
fn StopScript(a0: crate::global::Link<ScriptContext>) {
    crate::script::StopScript(a0.cast());
}
// Data tables (translate with cdata.py): gNullScriptPtr sScriptConditionTable sScriptStringVars

static sScriptConditionTable: Table<CArray<CArray<u8, 3>, 6>> =
    Table((&raw const crate::data::scrcmd::sScriptConditionTable).cast());
static sScriptStringVars: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::scrcmd::sScriptStringVars).cast());

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gRamScriptRetAddr: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAddressOffset: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPauseCounter: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMovingNpcId: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMovingNpcMapGroup: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMovingNpcMapNum: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFieldEffectScriptId: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sBrailleWindowId: crate::global::Global<u8> = crate::global::Global::new(0);

use crate::agb_main::gMain;
use crate::ffi::{
    gSpecialVar_0x8000, gSpecialVar_0x8001, gSpecialVar_0x8002, gSpecialVar_0x8004,
    gSpecialVar_Result,
};
use crate::script_menu::ScriptMenu_HidePokemonPic;
use crate::string_util::gStringVar4;

/// `gStdStrings`: texts, whose addresses the data file keeps as plain pointers.
pub(crate) static gStdStrings: crate::c::Table<crate::c::CArray<crate::global::Link<u8>, 30>> =
    crate::c::Table((&raw const crate::data::script_menu::gStdStrings).cast());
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
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

#[unsafe(no_mangle)]
pub fn ScrCmd_nop(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_nop1(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_end(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    StopScript(crate::global::Loan::to(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_gotonative(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let addr: Option<fn() -> u8> = unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<usize, Option<fn() -> u8>>(ScriptReadWord(ctx) as usize)
    };
    SetupNativeScript(crate::global::Loan::to(ctx), addr);
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_special(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u16 = ScriptReadHalfword(ctx);
    (*crate::label!(gSpecials).cast::<CArray<Option<fn() -> u16>, 0>>())[index]
        .unwrap_or_else(|| crate::c::missing())();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_specialvar(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut var: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    *var = (*crate::label!(gSpecials).cast::<CArray<Option<fn() -> u16>, 0>>())
        [ScriptReadHalfword(ctx)]
    .unwrap_or_else(|| crate::c::missing())();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_callnative(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let func: Option<fn()> = unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<usize, Option<fn()>>(ScriptReadWord(ctx) as usize)
    };
    func.unwrap_or_else(|| crate::c::missing())();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitstate(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_goto(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let ptr: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    ScriptJump(ctx, ptr);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_return(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    ScriptReturn(ctx);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_call(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let ptr: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    ScriptCall(ctx, ptr);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_goto_if(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let condition: i32 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    }) as i32;
    let ptr: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    if sScriptConditionTable[condition][crate::gl!(ctx.comparisonResult)] == 1 {
        ScriptJump(ctx, ptr);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_call_if(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let condition: i32 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    }) as i32;
    let ptr: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    if sScriptConditionTable[condition][crate::gl!(ctx.comparisonResult)] == 1 {
        ScriptCall(ctx, ptr);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setvaddress(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let addr1: u32 = crate::gl!(ctx.scriptPtr).ptr() as usize as u32 - 1;
    let addr2: u32 = ScriptReadWord(ctx);
    sAddressOffset.set(addr2 - addr1);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_vgoto(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let addr: u32 = ScriptReadWord(ctx);
    ScriptJump(ctx, unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new((addr - sAddressOffset.get()) as usize as *mut u8)
    });
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_vcall(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let addr: u32 = ScriptReadWord(ctx);
    ScriptCall(ctx, unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new((addr - sAddressOffset.get()) as usize as *mut u8)
    });
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_vgoto_if(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let condition: i32 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    }) as i32;
    let ptr: crate::global::Loan<'_, u8> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new((ScriptReadWord(ctx) - sAddressOffset.get()) as usize as *mut u8)
    };
    if sScriptConditionTable[condition][crate::gl!(ctx.comparisonResult)] == 1 {
        ScriptJump(ctx, ptr);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_vcall_if(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let condition: i32 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    }) as i32;
    let ptr: crate::global::Loan<'_, u8> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new((ScriptReadWord(ctx) - sAddressOffset.get()) as usize as *mut u8)
    };
    if sScriptConditionTable[condition][crate::gl!(ctx.comparisonResult)] == 1 {
        ScriptCall(ctx, ptr);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_gotostd(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let ptr: crate::global::Loan<'_, crate::global::Link<u8>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::<crate::global::Link<u8>>::new(
            crate::asmdata::gStdScripts.cast_mut().cast(),
        )
        .at(index)
    };
    if ptr.ptr() < crate::asmdata::gStdScripts_End.cast_mut().cast() {
        ScriptJump(ctx, *ptr);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_callstd(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let ptr: crate::global::Loan<'_, crate::global::Link<u8>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::<crate::global::Link<u8>>::new(
            crate::asmdata::gStdScripts.cast_mut().cast(),
        )
        .at(index)
    };
    if ptr.ptr() < crate::asmdata::gStdScripts_End.cast_mut().cast() {
        ScriptCall(ctx, *ptr);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_gotostd_if(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let condition: i32 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    }) as i32;
    let index: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    if sScriptConditionTable[condition][crate::gl!(ctx.comparisonResult)] == 1 {
        let ptr: crate::global::Loan<'_, crate::global::Link<u8>> = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::<crate::global::Link<u8>>::new(
                crate::asmdata::gStdScripts.cast_mut().cast(),
            )
            .at(index)
        };
        if ptr.ptr() < crate::asmdata::gStdScripts_End.cast_mut().cast() {
            ScriptJump(ctx, *ptr);
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_callstd_if(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let condition: i32 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    }) as i32;
    let index: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    if sScriptConditionTable[condition][crate::gl!(ctx.comparisonResult)] == 1 {
        let ptr: crate::global::Loan<'_, crate::global::Link<u8>> = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::<crate::global::Link<u8>>::new(
                crate::asmdata::gStdScripts.cast_mut().cast(),
            )
            .at(index)
        };
        if ptr.ptr() < crate::asmdata::gStdScripts_End.cast_mut().cast() {
            ScriptCall(ctx, *ptr);
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_returnram(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    ScriptJump(ctx, crate::gl!(gRamScriptRetAddr));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_endram(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    ClearRamScript();
    StopScript(crate::global::Loan::to(ctx));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setmysteryeventstatus(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let status: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    SetMysteryEventScriptStatus(status as u32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_loadword(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    crate::gl!(ctx.data[index] = ScriptReadWord(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_loadbytefromptr(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    crate::gl!(ctx.data[index] = *ScriptReadLink::<u8>(ctx) as u32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setptr(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let value: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    *ScriptReadLink::<u8>(ctx) = value;
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_loadbyte(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let index: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    crate::gl!(
        ctx.data[index] = *({
            let t4 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t4
        }) as u32
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setptrbyte(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    *ScriptReadLink::<u8>(ctx) = crate::gl!(ctx.data[index]) as u8;
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_copylocal(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let destIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let srcIndex: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    crate::gl!(ctx.data[destIndex] = crate::gl!(ctx.data[srcIndex]));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_copybyte(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut ptr: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    *ptr = *ScriptReadLink::<u8>(ctx);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setvar(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut ptr: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    *ptr = ScriptReadHalfword(ctx);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_copyvar(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut ptr: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    *ptr = *GetVarPointer(ScriptReadHalfword(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setorcopyvar(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut ptr: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    *ptr = VarGet(ScriptReadHalfword(ctx));
    FALSE
}
pub fn Compare(a: u16, b: u16) -> u8 {
    if a < b {
        return 0;
    }
    if a == b {
        return 1;
    }
    2
}
#[unsafe(no_mangle)]
pub fn ScrCmd_compare_local_to_local(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let value1: u8 = crate::gl!(
        ctx.data[*({
            let t2 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t2
        })]
    ) as u8;
    let value2: u8 = crate::gl!(
        ctx.data[*({
            let t4 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t4
        })]
    ) as u8;
    crate::gl!(ctx.comparisonResult = Compare(value1 as u16, value2 as u16));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_compare_local_to_value(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let value1: u8 = crate::gl!(
        ctx.data[*({
            let t2 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t2
        })]
    ) as u8;
    let value2: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    crate::gl!(ctx.comparisonResult = Compare(value1 as u16, value2 as u16));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_compare_local_to_ptr(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let value1: u8 = crate::gl!(
        ctx.data[*({
            let t2 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t2
        })]
    ) as u8;
    let value2: u8 = *ScriptReadLink::<u8>(ctx);
    crate::gl!(ctx.comparisonResult = Compare(value1 as u16, value2 as u16));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_compare_ptr_to_local(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let value1: u8 = *ScriptReadLink::<u8>(ctx);
    let value2: u8 = crate::gl!(
        ctx.data[*({
            let t2 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t2
        })]
    ) as u8;
    crate::gl!(ctx.comparisonResult = Compare(value1 as u16, value2 as u16));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_compare_ptr_to_value(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let value1: u8 = *ScriptReadLink::<u8>(ctx);
    let value2: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    crate::gl!(ctx.comparisonResult = Compare(value1 as u16, value2 as u16));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_compare_ptr_to_ptr(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let value1: u8 = *ScriptReadLink::<u8>(ctx);
    let value2: u8 = *ScriptReadLink::<u8>(ctx);
    crate::gl!(ctx.comparisonResult = Compare(value1 as u16, value2 as u16));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_compare_var_to_value(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let value1: u16 = *GetVarPointer(ScriptReadHalfword(ctx));
    let value2: u16 = ScriptReadHalfword(ctx);
    crate::gl!(ctx.comparisonResult = Compare(value1, value2));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_compare_var_to_var(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let ptr1: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    let ptr2: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    crate::gl!(ctx.comparisonResult = Compare(*ptr1, *ptr2));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_addvar(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut ptr: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    *ptr += ScriptReadHalfword(ctx);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_subvar(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut ptr: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    *ptr -= VarGet(ScriptReadHalfword(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_random(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let max: u16 = VarGet(ScriptReadHalfword(ctx));
    gSpecialVar_Result.set(rem_i32(Random() as i32, max as i32) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_additem(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    let quantity: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    gSpecialVar_Result.set(AddBagItem(itemId, quantity as u8 as u16) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_removeitem(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    let quantity: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    gSpecialVar_Result.set(RemoveBagItem(itemId, quantity as u8 as u16) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkitemspace(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    let quantity: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    gSpecialVar_Result.set(CheckBagHasSpace(itemId, quantity as u8 as u16) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkitem(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    let quantity: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    gSpecialVar_Result.set(CheckBagHasItem(itemId, quantity as u8 as u16) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkitemtype(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    gSpecialVar_Result.set(GetPocketByItemId(itemId) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_addpcitem(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    let quantity: u16 = VarGet(ScriptReadHalfword(ctx));
    gSpecialVar_Result.set(AddPCItem(itemId, quantity) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkpcitem(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    let quantity: u16 = VarGet(ScriptReadHalfword(ctx));
    gSpecialVar_Result.set(CheckPCHasItem(itemId, quantity) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_adddecoration(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let decorId: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    gSpecialVar_Result.set(DecorationAdd(decorId as u8) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_removedecoration(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let decorId: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    gSpecialVar_Result.set(DecorationRemove(decorId as u8) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkdecorspace(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let decorId: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    gSpecialVar_Result.set(DecorationCheckSpace(decorId as u8) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkdecor(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let decorId: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    gSpecialVar_Result.set(CheckHasDecoration(decorId as u8) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setflag(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    FlagSet(ScriptReadHalfword(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_clearflag(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    FlagClear(ScriptReadHalfword(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkflag(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    crate::gl!(ctx.comparisonResult = FlagGet(ScriptReadHalfword(ctx)));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_incrementgamestat(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    IncrementGameStat(
        *({
            let t2 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t2
        }),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_animateflash(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    AnimateFlash(
        *({
            let t2 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t2
        }),
    );
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setflashlevel(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    SetFlashLevel(VarGet(ScriptReadHalfword(ctx)) as i32);
    FALSE
}
pub(crate) fn IsPaletteNotActive() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_fadescreen(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    FadeScreen(
        *({
            let t2 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t2
        }),
        0,
    );
    SetupNativeScript(crate::global::Loan::to(ctx), Some(IsPaletteNotActive));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_fadescreenspeed(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let mode: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let speed: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    FadeScreen(mode, speed as i8);
    SetupNativeScript(crate::global::Loan::to(ctx), Some(IsPaletteNotActive));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_fadescreenswapbuffers(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let mode: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    match mode {
        FADE_FROM_BLACK | FADE_FROM_WHITE => {
            CpuSet(
                crate::global::Loan::to(crate::gl!(&gPaletteDecompressionBuffer[0])).cast(),
                crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast(),
                0x4000100,
            );
            FadeScreen(mode, 0);
        }
        _ => {
            CpuSet(
                crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast(),
                crate::global::Loan::to(crate::gl!(&gPaletteDecompressionBuffer[0])).cast(),
                0x4000100,
            );
            FadeScreen(mode, 0);
        }
    }
    SetupNativeScript(crate::global::Loan::to(ctx), Some(IsPaletteNotActive));
    TRUE
}
pub(crate) fn RunPauseTimer() -> u8 {
    if ({
        sPauseCounter.set(sPauseCounter.get() - 1);
        sPauseCounter.get()
    }) == 0
    {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_delay(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    sPauseCounter.set(ScriptReadHalfword(ctx));
    SetupNativeScript(crate::global::Loan::to(ctx), Some(RunPauseTimer));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_initclock(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let hour: u8 = VarGet(ScriptReadHalfword(ctx)) as u8;
    let minute: u8 = VarGet(ScriptReadHalfword(ctx)) as u8;
    RtcInitLocalTimeOffset(hour as i32, minute as i32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_dotimebasedevents(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    DoTimeBasedEvents();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_gettime(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    RtcCalcLocalTime();
    gSpecialVar_0x8000.set(crate::gl!(gLocalTime.hours) as u16);
    gSpecialVar_0x8001.set(crate::gl!(gLocalTime.minutes) as u16);
    gSpecialVar_0x8002.set(crate::gl!(gLocalTime.seconds) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setweather(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let weather: u16 = VarGet(ScriptReadHalfword(ctx));
    SetSavedWeather(weather as u32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_resetweather(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    SetSavedWeatherFromCurrMapHeader();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_doweather(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    DoCurrentWeather();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setstepcallback(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    ActivatePerStepCallback(
        *({
            let t2 = crate::gl!(ctx.scriptPtr);
            crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
            t2
        }),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setmaplayoutindex(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let value: u16 = VarGet(ScriptReadHalfword(ctx));
    SetCurrentMapLayout(value);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_warp(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetWarpDestination(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    DoWarp();
    ResetInitialPlayerAvatarState();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_warpsilent(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetWarpDestination(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    DoDiveWarp();
    ResetInitialPlayerAvatarState();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_warpdoor(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetWarpDestination(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    DoDoorWarp();
    ResetInitialPlayerAvatarState();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_warphole(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x).cast(),
        crate::global::Loan::of(&mut y).cast(),
    );
    if mapGroup == 255 && mapNum == 255 {
        SetWarpDestinationToFixedHoleWarp(
            x as i16 - MAP_OFFSET as i16,
            y as i16 - MAP_OFFSET as i16,
        );
    } else {
        SetWarpDestination(
            mapGroup as i8,
            mapNum as i8,
            WARP_ID_NONE,
            x as i8 - MAP_OFFSET as i8,
            y as i8 - MAP_OFFSET as i8,
        );
    }
    DoFallWarp();
    ResetInitialPlayerAvatarState();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_warpteleport(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetWarpDestination(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    DoTeleportTileWarp();
    ResetInitialPlayerAvatarState();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_warpmossdeepgym(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetWarpDestination(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    DoMossdeepGymWarp();
    ResetInitialPlayerAvatarState();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setwarp(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetWarpDestination(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setdynamicwarp(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetDynamicWarpWithCoords(
        0,
        mapGroup as i8,
        mapNum as i8,
        warpId as i8,
        x as i8,
        y as i8,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setdivewarp(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetFixedDiveWarp(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setholewarp(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetFixedHoleWarp(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setescapewarp(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetEscapeWarp(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_getplayerxy(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut pX: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    let mut pY: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    *pX = crate::gl!((crate::save_blocks::save1()).pos.x) as u16;
    *pY = crate::gl!((crate::save_blocks::save1()).pos.y) as u16;
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_getpartysize(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    gSpecialVar_Result.set(CalculatePlayerPartyCount() as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_playse(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    PlaySE(ScriptReadHalfword(ctx));
    FALSE
}
pub(crate) fn WaitForSoundEffectFinish() -> u8 {
    if IsSEPlaying() == 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitse(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    SetupNativeScript(crate::global::Loan::to(ctx), Some(WaitForSoundEffectFinish));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_playfanfare(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    PlayFanfare(ScriptReadHalfword(ctx));
    FALSE
}
pub(crate) fn WaitForFanfareFinish() -> u8 {
    IsFanfareTaskInactive()
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitfanfare(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    SetupNativeScript(crate::global::Loan::to(ctx), Some(WaitForFanfareFinish));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_playbgm(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let songId: u16 = ScriptReadHalfword(ctx);
    let save: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    if save == TRUE {
        Overworld_SetSavedMusic(songId);
    }
    PlayNewMapMusic(songId);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_savebgm(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    Overworld_SetSavedMusic(ScriptReadHalfword(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_fadedefaultbgm(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    Overworld_ChangeMusicToDefault();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_fadenewbgm(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    Overworld_ChangeMusicTo(ScriptReadHalfword(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_fadeoutbgm(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let speed: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    if speed != 0 {
        FadeOutBGMTemporarily(4 * speed);
    } else {
        FadeOutBGMTemporarily(4);
    }
    SetupNativeScript(crate::global::Loan::to(ctx), Some(IsBGMPausedOrStopped));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_fadeinbgm(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let speed: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    if speed != 0 {
        FadeInBGM(4 * speed);
    } else {
        FadeInBGM(4);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_applymovement(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let movementScript: crate::global::Loan<'_, u8> = { ScriptReadLink(ctx) };
    ScriptMovement_StartObjectMovementScript(
        localId as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
        movementScript.rom(),
    );
    sMovingNpcId.set(localId);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_applymovementat(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let movementScript: crate::global::Loan<'_, u8> = { ScriptReadLink(ctx) };
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    ScriptMovement_StartObjectMovementScript(localId as u8, mapNum, mapGroup, movementScript.rom());
    sMovingNpcId.set(localId);
    FALSE
}
pub(crate) fn WaitForMovementFinish() -> u8 {
    ScriptMovement_IsObjectMovementFinished(
        sMovingNpcId.get() as u8,
        sMovingNpcMapNum.get() as u8,
        sMovingNpcMapGroup.get() as u8,
    )
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitmovement(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    if localId != LOCALID_NONE as u16 {
        sMovingNpcId.set(localId);
    }
    sMovingNpcMapGroup.set(crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u16);
    sMovingNpcMapNum.set(crate::gl!((crate::save_blocks::save1()).location.mapNum) as u16);
    SetupNativeScript(crate::global::Loan::to(ctx), Some(WaitForMovementFinish));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitmovementat(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    if localId != LOCALID_NONE as u16 {
        sMovingNpcId.set(localId);
    }
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    sMovingNpcMapGroup.set(mapGroup as u16);
    sMovingNpcMapNum.set(mapNum as u16);
    SetupNativeScript(crate::global::Loan::to(ctx), Some(WaitForMovementFinish));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_removeobject(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    RemoveObjectEventByLocalIdAndMap(
        localId as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_removeobjectat(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let objectId: u16 = VarGet(ScriptReadHalfword(ctx));
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    RemoveObjectEventByLocalIdAndMap(objectId as u8, mapNum, mapGroup);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_addobject(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let objectId: u16 = VarGet(ScriptReadHalfword(ctx));
    TrySpawnObjectEvent(
        objectId as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_addobjectat(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let objectId: u16 = VarGet(ScriptReadHalfword(ctx));
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    TrySpawnObjectEvent(objectId as u8, mapNum, mapGroup);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setobjectxy(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    TryMoveObjectEventToMapCoords(
        localId as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
        x as i16,
        y as i16,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setobjectxyperm(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetObjEventTemplateCoords(localId as u8, x as i16, y as i16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_copyobjectxytoperm(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    TryOverrideObjectEventTemplateCoords(
        localId as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_showobjectat(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    SetObjectInvisibility(localId as u8, mapNum, mapGroup, FALSE);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_hideobjectat(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    SetObjectInvisibility(localId as u8, mapNum, mapGroup, TRUE);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setobjectsubpriority(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let priority: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    SetObjectSubpriority(localId as u8, mapNum, mapGroup, priority + 83);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_resetobjectsubpriority(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    ResetObjectSubpriority(localId as u8, mapNum, mapGroup);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_faceplayer(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    if crate::gl!(gObjectEvents[crate::gl!(gSelectedObjectEvent)].active()) != 0 {
        ObjectEventFaceOppositeDirection(
            {
                let gl_s0 = crate::gl!(gSelectedObjectEvent);
                crate::gl!(&gObjectEvents[gl_s0])
            },
            GetPlayerFacingDirection(),
        );
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_turnobject(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let direction: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    ObjectEventTurnByLocalIdAndMap(
        localId as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
        direction,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setobjectmovementtype(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let localId: u16 = VarGet(ScriptReadHalfword(ctx));
    let movementType: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    SetObjEventTemplateMovementType(localId as u8, movementType);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_createvobject(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let graphicsId: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let virtualObjId: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u32 = VarGet(ScriptReadHalfword(ctx)) as u32;
    let elevation: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let direction: u8 = *({
        let t8 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t8
    });
    CreateVirtualObject(
        graphicsId,
        virtualObjId,
        x as i16,
        y as i16,
        elevation,
        direction,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_turnvobject(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let virtualObjId: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let direction: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    TurnVirtualObject(virtualObjId, direction);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_lockall(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    if IsOverworldLinkActive() != 0 {
        return FALSE;
    } else {
        FreezeObjects_WaitForPlayer();
        SetupNativeScript(crate::global::Loan::to(ctx), Some(IsFreezePlayerFinished));
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_lock(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    if IsOverworldLinkActive() != 0 {
        return FALSE;
    } else {
        if crate::gl!(gObjectEvents[crate::gl!(gSelectedObjectEvent)].active()) != 0 {
            FreezeObjects_WaitForPlayerAndSelected();
            SetupNativeScript(
                crate::global::Loan::to(ctx),
                Some(IsFreezeSelectedObjectAndPlayerFinished),
            );
        } else {
            FreezeObjects_WaitForPlayer();
            SetupNativeScript(crate::global::Loan::to(ctx), Some(IsFreezePlayerFinished));
        }
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_releaseall(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    HideFieldMessageBox();
    let playerObjectId: u8 = GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0);
    ObjectEventClearHeldMovementIfFinished(crate::gl!(&gObjectEvents[playerObjectId]));
    ScriptMovement_UnfreezeObjectEvents();
    UnfreezeObjectEvents();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_release(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    HideFieldMessageBox();
    if crate::gl!(gObjectEvents[crate::gl!(gSelectedObjectEvent)].active()) != 0 {
        ObjectEventClearHeldMovementIfFinished({
            let gl_s0 = crate::gl!(gSelectedObjectEvent);
            crate::gl!(&gObjectEvents[gl_s0])
        });
    }
    let playerObjectId: u8 = GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0);
    ObjectEventClearHeldMovementIfFinished(crate::gl!(&gObjectEvents[playerObjectId]));
    ScriptMovement_UnfreezeObjectEvents();
    UnfreezeObjectEvents();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_message(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut msg: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    if msg.is_null() {
        msg = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(crate::gl!(ctx.data[0]) as usize as *mut u8)
        };
    }
    ShowFieldMessage(msg.rom());
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_pokenavcall(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut msg: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    if msg.is_null() {
        msg = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(crate::gl!(ctx.data[0]) as usize as *mut u8)
        };
    }
    ShowPokenavFieldMessage(msg.rom());
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_messageautoscroll(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut msg: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    if msg.is_null() {
        msg = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(crate::gl!(ctx.data[0]) as usize as *mut u8)
        };
    }
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_autoScroll(TRUE);
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_forceMidTextSpeed(TRUE);
    ShowFieldAutoScrollMessage(msg.rom());
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_messageinstant(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut msg: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    if msg.is_null() {
        msg = unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(crate::gl!(ctx.data[0]) as usize as *mut u8)
        };
    }
    LoadMessageBoxAndBorderGfx();
    DrawDialogueFrame(0, TRUE);
    AddTextPrinterParameterized(0, FONT_NORMAL, msg, 0, 1, 0, None);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitmessage(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    SetupNativeScript(crate::global::Loan::to(ctx), Some(IsFieldMessageBoxHidden));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_closemessage(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    HideFieldMessageBox();
    FALSE
}
pub(crate) fn WaitForAorBPress() -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        return TRUE;
    }
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitbuttonpress(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    SetupNativeScript(crate::global::Loan::to(ctx), Some(WaitForAorBPress));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_yesnobox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let left: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let top: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    if ScriptMenu_YesNo(left, top) == TRUE {
        ScriptContext_Stop();
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_multichoice(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let left: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let top: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let multichoiceId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let ignoreBPress: u8 = *({
        let t8 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t8
    });
    if ScriptMenu_Multichoice(left, top, multichoiceId, ignoreBPress) == TRUE {
        ScriptContext_Stop();
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_multichoicedefault(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let left: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let top: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let multichoiceId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let defaultChoice: u8 = *({
        let t8 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t8
    });
    let ignoreBPress: u8 = *({
        let t10 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t10
    });
    if ScriptMenu_MultichoiceWithDefault(left, top, multichoiceId, ignoreBPress, defaultChoice)
        == TRUE
    {
        ScriptContext_Stop();
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_drawbox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_multichoicegrid(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let left: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let top: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let multichoiceId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let numColumns: u8 = *({
        let t8 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t8
    });
    let ignoreBPress: u8 = *({
        let t10 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t10
    });
    if ScriptMenu_MultichoiceGrid(left, top, multichoiceId, ignoreBPress, numColumns) == TRUE {
        ScriptContext_Stop();
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_erasebox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let left: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let top: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let right: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let bottom: u8 = *({
        let t8 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t8
    });
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_drawboxtext(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let left: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let top: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let multichoiceId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let ignoreBPress: u8 = *({
        let t8 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t8
    });
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_showmonpic(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let species: u16 = VarGet(ScriptReadHalfword(ctx));
    let x: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let y: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    ScriptMenu_ShowPokemonPic(species, x, y);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_hidemonpic(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let func: Option<fn() -> u8> = ScriptMenu_HidePokemonPic();
    if func.is_none() {
        return FALSE;
    }
    SetupNativeScript(crate::global::Loan::to(ctx), func);
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_showcontestpainting(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let contestWinnerId: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    if contestWinnerId != CONTEST_WINNER_ARTIST {
        SetContestWinnerForPainting(contestWinnerId as i32);
    }
    ShowContestPainting();
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_braillemessage(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let ptr: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        (ptr.at(6)).rom(),
    );
    let mut width: u8 = (GetStringWidth(
        FONT_BRAILLE,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        -1,
    ) / 8) as u8;
    if width > 28 {
        width = 28;
    }
    let mut i: i32 = 0;
    let mut height: u8 = 4;
    while crate::gl!(gStringVar4[i]) != EOS {
        if crate::gl!(
            gStringVar4[{
                let t1 = i;
                i += 1;
                t1
            }]
        ) == CHAR_NEWLINE
        {
            height += 3;
        }
    }
    if height > 18 {
        height = 18;
    }
    let mut temp: u8 = width + 2;
    let mut xWindow: u8 = ((30 - temp as i32) / 2) as u8;
    temp = height + 2;
    let mut yText: u8 = ((20 - temp as i32) / 2) as u8;
    let mut xText: u8 = xWindow;
    xWindow += 1;
    let yWindow: u8 = yText;
    yText += 2;
    xText = (xWindow - xText - 1) * 8 + 3;
    yText = (yText - yWindow - 1) * 8;
    let winTemplate: WindowTemplate =
        CreateWindowTemplate(0, xWindow, yWindow + 1, width, height, 0xF, 0x1);
    sBrailleWindowId.set(AddWindow(&winTemplate) as u8);
    LoadUserWindowBorderGfx(sBrailleWindowId.get(), 0x214, 224);
    DrawStdWindowFrame(sBrailleWindowId.get(), FALSE);
    PutWindowTilemap(sBrailleWindowId.get());
    FillWindowPixelBuffer(sBrailleWindowId.get(), 17);
    AddTextPrinterParameterized(
        sBrailleWindowId.get(),
        FONT_BRAILLE,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        xText,
        yText,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(sBrailleWindowId.get(), COPYWIN_FULL);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_closebraillemessage(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    CloseBrailleWindow();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_vmessage(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let msg: u32 = ScriptReadWord(ctx);
    ShowFieldMessage(unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        crate::global::Rom::new((msg - sAddressOffset.get()) as usize as *mut u8)
    });
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferspeciesname(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let species: u16 = VarGet(ScriptReadHalfword(ctx));
    StringCopy(
        sScriptStringVars[stringVarIndex],
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species],
        ),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferleadmonspeciesname(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let dest: crate::global::Loan<'_, u8> = sScriptStringVars[stringVarIndex];
    let partyIndex: u8 = GetLeadMonIndex();
    let species: u32 = GetMonData3(
        crate::gl!(&gPlayerParty[partyIndex]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    );
    StringCopy(
        dest,
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[species],
        ),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferpartymonnick(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let partyIndex: u16 = VarGet(ScriptReadHalfword(ctx));
    GetMonData3(
        crate::gl!(&gPlayerParty[partyIndex]),
        MON_DATA_NICKNAME,
        sScriptStringVars[stringVarIndex],
    );
    StringGet_Nickname(sScriptStringVars[stringVarIndex]);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferitemname(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    CopyItemName(itemId, sScriptStringVars[stringVarIndex]);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferitemnameplural(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let itemId: u16 = VarGet(ScriptReadHalfword(ctx));
    let quantity: u16 = VarGet(ScriptReadHalfword(ctx));
    CopyItemNameHandlePlural(itemId, sScriptStringVars[stringVarIndex], quantity as u32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferdecorationname(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let decorId: u16 = VarGet(ScriptReadHalfword(ctx));
    StringCopy(
        sScriptStringVars[stringVarIndex],
        crate::global::Link::first(
            &(*crate::c::view::<CArray<Decoration, 0>, _>(&crate::data::decoration::gDecorations))
                [decorId]
                .name,
        )
        .rom(),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_buffermovename(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let r#move: u16 = VarGet(ScriptReadHalfword(ctx));
    StringCopy(
        sScriptStringVars[stringVarIndex],
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[r#move],
        ),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_buffernumberstring(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let num: u16 = VarGet(ScriptReadHalfword(ctx));
    let numDigits: u8 = CountDigits(num as i32) as u8;
    ConvertIntToDecimalStringN(
        sScriptStringVars[stringVarIndex],
        num as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        numDigits,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferstdstring(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let index: u16 = VarGet(ScriptReadHalfword(ctx));
    StringCopy(
        sScriptStringVars[stringVarIndex],
        crate::scrcmd::gStdStrings[index].rom(),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_buffercontestname(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let category: u16 = VarGet(ScriptReadHalfword(ctx));
    BufferContestName(sScriptStringVars[stringVarIndex], category as u8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferstring(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let text: crate::global::Loan<'_, u8> = ScriptReadLink::<u8>(ctx);
    StringCopy(sScriptStringVars[stringVarIndex], text.rom());
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_vbuffermessage(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let ptr: crate::global::Loan<'_, u8> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new((ScriptReadWord(ctx) - sAddressOffset.get()) as usize as *mut u8)
    };
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        ptr.rom(),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_vbufferstring(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let addr: u32 = ScriptReadWord(ctx);
    let src: crate::global::Loan<'_, u8> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new((addr - sAddressOffset.get()) as usize as *mut u8)
    };
    let dest: crate::global::Loan<'_, u8> = sScriptStringVars[stringVarIndex];
    StringCopy(dest, src.rom());
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_bufferboxname(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let boxId: u16 = VarGet(ScriptReadHalfword(ctx));
    StringCopy(
        sScriptStringVars[stringVarIndex],
        GetBoxNamePtr(boxId as u8).rom(),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_givemon(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let species: u16 = VarGet(ScriptReadHalfword(ctx));
    let level: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let item: u16 = VarGet(ScriptReadHalfword(ctx));
    let unkParam1: u32 = ScriptReadWord(ctx);
    let unkParam2: u32 = ScriptReadWord(ctx);
    let unkParam3: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    gSpecialVar_Result
        .set(ScriptGiveMon(species, level, item, unkParam1, unkParam2, unkParam3) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_giveegg(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let species: u16 = VarGet(ScriptReadHalfword(ctx));
    gSpecialVar_Result.set(ScriptGiveEgg(species) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setmonmove(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let partyIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let slot: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let r#move: u16 = ScriptReadHalfword(ctx);
    ScriptSetMonMoveSlot(partyIndex, r#move, slot);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkpartymove(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let r#move: u16 = ScriptReadHalfword(ctx);
    gSpecialVar_Result.set(PARTY_SIZE as u16);
    for i in 0..(PARTY_SIZE as u8) {
        let species: u16 = GetMonData3(
            crate::gl!(&gPlayerParty[i]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) as u16;
        if species == 0 {
            break;
        }
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0
            && MonKnowsMove(crate::gl!(&gPlayerParty[i]), r#move) == TRUE
        {
            gSpecialVar_Result.set(i as u16);
            gSpecialVar_0x8004.set(species);
            break;
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_addmoney(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let amount: u32 = ScriptReadWord(ctx);
    let ignore: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    if ignore == 0 {
        AddMoney(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).money)),
            amount,
        );
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_removemoney(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let amount: u32 = ScriptReadWord(ctx);
    let ignore: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    if ignore == 0 {
        RemoveMoney(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).money)),
            amount,
        );
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkmoney(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let amount: u32 = ScriptReadWord(ctx);
    let ignore: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    if ignore == 0 {
        gSpecialVar_Result.set(IsEnoughMoney(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).money)),
            amount,
        ) as u16);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_showmoneybox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let x: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let y: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let ignore: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    if ignore == 0 {
        DrawMoneyBox(
            GetMoney(crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).money
            ))) as i32,
            x,
            y,
        );
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_hidemoneybox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    HideMoneyBox();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_updatemoneybox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let x: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let y: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let ignore: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    if ignore == 0 {
        ChangeAmountInMoneyBox(GetMoney(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).money
        ))) as i32);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_showcoinsbox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let x: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let y: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    ShowCoinsWindow(GetCoins() as u32, x, y);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_hidecoinsbox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let x: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let y: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    HideCoinsWindow();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_updatecoinsbox(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let x: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let y: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    PrintCoinsString(GetCoins() as u32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_trainerbattle(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    crate::gl!(ctx.scriptPtr = BattleSetup_ConfigureTrainerBattle(crate::gl!(ctx.scriptPtr)));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_dotrainerbattle(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    BattleSetup_StartTrainerBattle();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_gotopostbattlescript(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    crate::gl!(ctx.scriptPtr = BattleSetup_GetScriptAddrAfterBattle());
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_gotobeatenscript(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    crate::gl!(ctx.scriptPtr = BattleSetup_GetTrainerPostBattleScript());
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checktrainerflag(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u16 = VarGet(ScriptReadHalfword(ctx));
    crate::gl!(ctx.comparisonResult = HasTrainerBeenFought(index));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_settrainerflag(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u16 = VarGet(ScriptReadHalfword(ctx));
    SetTrainerFlag(index);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_cleartrainerflag(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let index: u16 = VarGet(ScriptReadHalfword(ctx));
    ClearTrainerFlag(index);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setwildbattle(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let species: u16 = ScriptReadHalfword(ctx);
    let level: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let item: u16 = ScriptReadHalfword(ctx);
    CreateScriptedWildMon(species, level, item);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_dowildbattle(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    BattleSetup_StartScriptedWildBattle();
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_pokemart(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let ptr: crate::global::Loan<'_, u8> = { ScriptReadLink(ctx) };
    CreatePokemartMenu(ptr.cast());
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_pokemartdecoration(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let ptr: crate::global::Loan<'_, u8> = { ScriptReadLink(ctx) };
    CreateDecorationShop1Menu(ptr.cast());
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_pokemartdecoration2(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let ptr: crate::global::Loan<'_, u8> = { ScriptReadLink(ctx) };
    CreateDecorationShop2Menu(ptr.cast());
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_playslotmachine(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let machineId: u8 = VarGet(ScriptReadHalfword(ctx)) as u8;
    PlaySlotMachine(machineId, Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setberrytree(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    let treeId: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let berry: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let growthStage: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    if berry == 0 {
        PlantBerryTree(treeId, berry, growthStage, FALSE);
    } else {
        PlantBerryTree(treeId, berry, growthStage, FALSE);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_getpokenewsactive(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let newsKind: u16 = VarGet(ScriptReadHalfword(ctx));
    gSpecialVar_Result.set(IsPokeNewsActive(newsKind as u8) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_choosecontestmon(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    ChooseContestMon();
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_startcontest(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    StartContest();
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_showcontestresults(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    ShowContestResults();
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_contestlinktransfer(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    ContestLinkTransfer(gSpecialVar_ContestCategory.get() as u8);
    ScriptContext_Stop();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_dofieldeffect(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let effectId: u16 = VarGet(ScriptReadHalfword(ctx));
    sFieldEffectScriptId.set(effectId);
    FieldEffectStart(sFieldEffectScriptId.get() as u8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setfieldeffectargument(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let argNum: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    crate::gl!(gFieldEffectArguments[argNum] = VarGet(ScriptReadHalfword(ctx)) as i16 as i32);
    FALSE
}
pub(crate) fn WaitForFieldEffectFinish() -> u8 {
    if FieldEffectActiveListContains(sFieldEffectScriptId.get() as u8) == 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitfieldeffect(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    sFieldEffectScriptId.set(VarGet(ScriptReadHalfword(ctx)));
    SetupNativeScript(crate::global::Loan::to(ctx), Some(WaitForFieldEffectFinish));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setrespawn(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let healLocationId: u16 = VarGet(ScriptReadHalfword(ctx));
    SetLastHealLocationWarp(healLocationId as u8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkplayergender(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    gSpecialVar_Result.set(crate::gl!((crate::save_blocks::save2()).playerGender) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_playmoncry(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let species: u16 = VarGet(ScriptReadHalfword(ctx));
    let mode: u16 = VarGet(ScriptReadHalfword(ctx));
    PlayCry_Script(species, mode as u8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitmoncry(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    SetupNativeScript(crate::global::Loan::to(ctx), Some(IsCryFinished));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setmetatile(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut x: u16 = VarGet(ScriptReadHalfword(ctx));
    let mut y: u16 = VarGet(ScriptReadHalfword(ctx));
    let metatileId: u16 = VarGet(ScriptReadHalfword(ctx));
    let isImpassable: u16 = VarGet(ScriptReadHalfword(ctx));
    x += MAP_OFFSET as u16;
    y += MAP_OFFSET as u16;
    if isImpassable == 0 {
        MapGridSetMetatileIdAt(x as i32, y as i32, metatileId);
    } else {
        MapGridSetMetatileIdAt(x as i32, y as i32, metatileId | MAPGRID_IMPASSABLE);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_opendoor(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut x: u16 = VarGet(ScriptReadHalfword(ctx));
    let mut y: u16 = VarGet(ScriptReadHalfword(ctx));
    x += MAP_OFFSET as u16;
    y += MAP_OFFSET as u16;
    PlaySE(GetDoorSoundEffect(x as u32, y as u32) as u16);
    FieldAnimateDoorOpen(x as u32, y as u32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_closedoor(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut x: u16 = VarGet(ScriptReadHalfword(ctx));
    let mut y: u16 = VarGet(ScriptReadHalfword(ctx));
    x += MAP_OFFSET as u16;
    y += MAP_OFFSET as u16;
    FieldAnimateDoorClose(x as u32, y as u32);
    FALSE
}
pub(crate) fn IsDoorAnimationStopped() -> u8 {
    if FieldIsDoorAnimationRunning() == 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_waitdooranim(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    SetupNativeScript(crate::global::Loan::to(ctx), Some(IsDoorAnimationStopped));
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setdooropen(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut x: u16 = VarGet(ScriptReadHalfword(ctx));
    let mut y: u16 = VarGet(ScriptReadHalfword(ctx));
    x += MAP_OFFSET as u16;
    y += MAP_OFFSET as u16;
    FieldSetDoorOpened(x as u32, y as u32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setdoorclosed(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut x: u16 = VarGet(ScriptReadHalfword(ctx));
    let mut y: u16 = VarGet(ScriptReadHalfword(ctx));
    x += MAP_OFFSET as u16;
    y += MAP_OFFSET as u16;
    FieldSetDoorClosed(x as u32, y as u32);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_addelevmenuitem(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let v3: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let v5: u16 = VarGet(ScriptReadHalfword(ctx));
    let v7: u16 = VarGet(ScriptReadHalfword(ctx));
    let v9: u16 = VarGet(ScriptReadHalfword(ctx));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_showelevmenu(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkcoins(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut ptr: crate::global::Loan<'_, u16> = GetVarPointer(ScriptReadHalfword(ctx));
    *ptr = GetCoins();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_addcoins(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let coins: u16 = VarGet(ScriptReadHalfword(ctx));
    if AddCoins(coins) == TRUE {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        gSpecialVar_Result.set(TRUE as u16);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_removecoins(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let coins: u16 = VarGet(ScriptReadHalfword(ctx));
    if RemoveCoins(coins) == TRUE {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        gSpecialVar_Result.set(TRUE as u16);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_moverotatingtileobjects(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let puzzleNumber: u16 = VarGet(ScriptReadHalfword(ctx));
    sMovingNpcId.set(MoveRotatingTileObjects(puzzleNumber as u8));
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_turnrotatingtileobjects(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    TurnRotatingTileObjects();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_initrotatingtilepuzzle(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let isTrickHouse: u16 = VarGet(ScriptReadHalfword(ctx));
    InitRotatingTilePuzzle(isTrickHouse as u8);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_freerotatingtilepuzzle(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    FreeRotatingTilePuzzle();
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_selectapproachingtrainer(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    crate::gl!(gSelectedObjectEvent = GetCurrentApproachingTrainerObjectEventId());
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_lockfortrainer(ctx: &crate::global::Global<ScriptContext>) -> u8 {
    if IsOverworldLinkActive() != 0 {
        return FALSE;
    } else {
        if crate::gl!(gObjectEvents[crate::gl!(gSelectedObjectEvent)].active()) != 0 {
            FreezeForApproachingTrainers();
            SetupNativeScript(
                crate::global::Loan::to(ctx),
                Some(IsFreezeObjectAndPlayerFinished),
            );
        }
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setmodernfatefulencounter(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mut isModernFatefulEncounter: u8 = TRUE;
    let partyIndex: u16 = VarGet(ScriptReadHalfword(ctx));
    SetMonData(
        crate::gl!(&gPlayerParty[partyIndex]),
        MON_DATA_MODERN_FATEFUL_ENCOUNTER,
        crate::global::Loan::of(&mut isModernFatefulEncounter).cast(),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_checkmodernfatefulencounter(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let partyIndex: u16 = VarGet(ScriptReadHalfword(ctx));
    gSpecialVar_Result.set(GetMonData3(
        crate::gl!(&gPlayerParty[partyIndex]),
        MON_DATA_MODERN_FATEFUL_ENCOUNTER,
        crate::global::Link::NULL,
    ) as u16);
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_trywondercardscript(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let script: crate::global::Loan<'_, u8> = GetSavedRamScriptIfValid();
    if !script.is_null() {
        crate::gl!(gRamScriptRetAddr = crate::gl!(ctx.scriptPtr));
        ScriptJump(ctx, script);
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_warpspinenter(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetWarpDestination(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    SetSpinStartFacingDir(GetPlayerFacingDirection());
    DoSpinEnterWarp();
    ResetInitialPlayerAvatarState();
    TRUE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_setmonmetlocation(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let partyIndex: u16 = VarGet(ScriptReadHalfword(ctx));
    let mut location: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    if partyIndex < PARTY_SIZE as u16 {
        SetMonData(
            crate::gl!(&gPlayerParty[partyIndex]),
            MON_DATA_MET_LOCATION,
            crate::global::Loan::of(&mut location).cast(),
        );
    }
    FALSE
}
fn CloseBrailleWindow() {
    ClearStdWindowAndFrame(sBrailleWindowId.get(), TRUE);
    RemoveWindow(sBrailleWindowId.get());
}
#[unsafe(no_mangle)]
pub fn ScrCmd_buffertrainerclassname(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let trainerClassId: u16 = VarGet(ScriptReadHalfword(ctx));
    StringCopy(
        sScriptStringVars[stringVarIndex],
        (GetTrainerClassNameFromId(trainerClassId)).rom(),
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScrCmd_buffertrainername(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let stringVarIndex: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let trainerClassId: u16 = VarGet(ScriptReadHalfword(ctx));
    StringCopy(
        sScriptStringVars[stringVarIndex],
        (GetTrainerNameFromId(trainerClassId)).rom(),
    );
    FALSE
}
pub fn SetMovingNpcId(npcId: u16) {
    sMovingNpcId.set(npcId);
}
#[unsafe(no_mangle)]
pub fn ScrCmd_warpwhitefade(ctx: crate::global::Ref<ScriptContext>) -> u8 {
    let mapGroup: u8 = *({
        let t2 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t2
    });
    let mapNum: u8 = *({
        let t4 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t4
    });
    let warpId: u8 = *({
        let t6 = crate::gl!(ctx.scriptPtr);
        crate::gl!(ctx.scriptPtr = crate::gl!(ctx.scriptPtr).at(1));
        t6
    });
    let x: u16 = VarGet(ScriptReadHalfword(ctx));
    let y: u16 = VarGet(ScriptReadHalfword(ctx));
    SetWarpDestination(mapGroup as i8, mapNum as i8, warpId as i8, x as i8, y as i8);
    DoWhiteFadeWarp();
    ResetInitialPlayerAvatarState();
    TRUE
}
