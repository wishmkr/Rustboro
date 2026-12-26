//! Translated from `src/item_use.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    dead_code,
    unused_assignments
)]

use crate::agb_main::gMain;
use crate::battle_main::gBattlerPartyIndexes;
use crate::battle_main::{gBattleTypeFlags, gBattlerInMenuId};
use crate::battle_pyramid::CurrentBattlePyramidLocation;
use crate::battle_pyramid_bag::{
    CloseBattlePyramidBag, DisplayItemMessageInBattlePyramid, Task_CloseBattlePyramidBagMessage,
    UpdatePyramidBagCursorPos, UpdatePyramidBagList, gPyramidBagMenu,
};
use crate::berry::{IsPlayerFacingEmptyBerryTreePatch, TryToWaterBerryTree};
use crate::berry_powder::GetBerryPowder;
use crate::bike::{GetOnOffBike, IsBikingDisallowedByPlayer};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::coins::GetCoins;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagClear, FlagGet, FlagSet, VarGet, VarSet};
use crate::event_object_lock::ScriptUnfreezeObjectEvents;
use crate::event_object_movement::{
    GetObjectEventIdByLocalIdAndMap, GetObjectEventIdByPosition,
    ObjectEventCheckHeldMovementStatus, ObjectEventClearHeldMovement,
    ObjectEventClearHeldMovementIfFinished, UnfreezeObjectEvent,
};
use crate::field_effect::StartEscapeRopeFieldEffect;
use crate::field_player_avatar::{
    GetPlayerFacingDirection, GetXYCoordsOneStepInFrontOfPlayer,
    IsPlayerFacingSurfableFishableWater, PlayerGetDestCoords, PlayerGetElevation,
    PlayerTurnInPlace, StartFishing, TestPlayerAvatarFlags, gObjectEvents,
};
use crate::field_screen_effect::{FadeInFromBlack, FieldCB_ReturnToFieldNoScript};
use crate::field_weather::{FadeScreen, IsWeatherNotFadingIn};
use crate::fieldmap::{
    GetMapConnectionAtPos, GetMapHeaderFromConnection, MapGridGetCollisionAt,
    MapGridGetMetatileBehaviorAt, gMapHeader,
};
use crate::item::{
    CopyItemName, GetItemFieldFunc, GetItemHoldEffectParam, GetItemPocket, GetItemSecondaryId,
    GetItemType, RemoveBagItem,
};
use crate::item_menu::{
    BagMenu_YesNo, CB2_ReturnToBagMenuPocket, CloseItemMessage, DisplayItemMessage,
    Task_FadeAndCloseBagMenu, UpdatePocketItemList, UpdatePocketListPosition, gBagMenu,
    gSpecialVar_ItemId,
};
use crate::mail::ReadMail;
use crate::menu::{ClearDialogWindowAndFrame, DisplayItemMessageOnField};
use crate::menu_helpers::MenuHelpers_IsLinkActive;
use crate::metatile_behavior::{
    MetatileBehavior_IsBridgeOverWaterNoEdge, MetatileBehavior_IsHorizontalRail,
    MetatileBehavior_IsIsolatedHorizontalRail, MetatileBehavior_IsIsolatedVerticalRail,
    MetatileBehavior_IsSurfableWaterOrUnderwater, MetatileBehavior_IsVerticalRail,
    MetatileBehavior_IsWaterfall,
};
use crate::overworld::{
    CB2_ReturnToField, CleanupOverworldWindowsAndTilemaps, IncrementGameStat,
    Overworld_IsBikingAllowed, Overworld_ResetStateAfterDigEscRope, ResetInitialPlayerAvatarState,
    gFieldCallback,
};
use crate::palette::gPaletteFade;
use crate::party_menu::{
    ChooseMonForInBattleItem, GetItemEffectType, ItemIdToBattleMoveId, ItemUseCB_EvolutionStone,
    ItemUseCB_Medicine, ItemUseCB_PPRecovery, ItemUseCB_PPUp, ItemUseCB_RareCandy,
    ItemUseCB_ReduceEV, ItemUseCB_SacredAsh, ItemUseCB_TMHM, gItemUseCB,
};
use crate::pokeblock::OpenPokeblockCase;
use crate::pokemon::{
    ExecuteTableBasedItemEffect, IsPlayerPartyAndPokemonStorageFull, UseStatIncreaseItem,
    gPlayerParty,
};
use crate::script::ScriptContext_SetupScript;
use crate::script::{LockPlayerFieldControls, UnlockPlayerFieldControls};
use crate::sound::{IsSEPlaying, PlaySE};
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy, StringExpandPlaceholders};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::task::{task_get, task_set, task_set_func};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
// The C's names for task and sprite data slots.
const tItemFound: usize = 2;
const tUsingRegisteredKeyItem: usize = 3;
const tEnigmaBerryType: usize = 4;
// Data tables (translate with cdata.py): sItemUseCallbacks sClockwiseDirections sUseTMHMYesNoFuncTable

static sClockwiseDirections: Table<CArray<u8, 4>> =
    Table::of(&crate::data::item_use::sClockwiseDirections);
static sItemUseCallbacks: Table<CArray<Option<fn()>, 3>> =
    Table::of(&crate::data::item_use::sItemUseCallbacks);
static sUseTMHMYesNoFuncTable: Table<YesNoFuncTable> =
    Table::of(&crate::data::item_use::sUseTMHMYesNoFuncTable);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sItemUseOnFieldCB: crate::global::Global<Option<fn(u8)>> =
    crate::global::Global::new(None);

fn SetUpItemUseCallback(taskId: u8) {
    let mut r#type: u8 = 0;
    if gSpecialVar_ItemId.get() == ITEM_ENIGMA_BERRY {
        r#type = task_get(taskId, tEnigmaBerryType) as u8 - 1;
    } else {
        r#type = GetItemType(gSpecialVar_ItemId.get()) - 1;
    }
    if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
        crate::gl!((gBagMenu.r()).newScreenCallback = sItemUseCallbacks[r#type]);
        Task_FadeAndCloseBagMenu(taskId);
    } else {
        crate::gl!((gPyramidBagMenu.r()).newScreenCallback = sItemUseCallbacks[r#type]);
        CloseBattlePyramidBag(taskId);
    }
}
fn SetUpItemUseOnFieldCallback(taskId: u8) {
    if task_get(taskId, tUsingRegisteredKeyItem) != TRUE as i16 {
        crate::gl!(gFieldCallback = Some(FieldCB_UseItemOnField));
        SetUpItemUseCallback(taskId);
    } else {
        sItemUseOnFieldCB
            .get()
            .unwrap_or_else(|| crate::c::missing())(taskId);
    }
}
pub(crate) fn FieldCB_UseItemOnField() {
    FadeInFromBlack();
    CreateTask(Some(Task_CallItemUseOnFieldCallback), 8);
}
pub(crate) fn Task_CallItemUseOnFieldCallback(taskId: u8) {
    if IsWeatherNotFadingIn() == 1 {
        sItemUseOnFieldCB
            .get()
            .unwrap_or_else(|| crate::c::missing())(taskId);
    }
}
fn DisplayCannotUseItemMessage(
    taskId: u8,
    isUsingRegisteredKeyItemOnField: u8,
    str: crate::global::Loan<'_, u8>,
) {
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        str.rom(),
    );
    if isUsingRegisteredKeyItemOnField == 0 {
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
            DisplayItemMessage(
                taskId,
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(CloseItemMessage),
            );
        } else {
            DisplayItemMessageInBattlePyramid(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_DadsAdvice),
                Some(Task_CloseBattlePyramidBagMessage),
            );
        }
    } else {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(Task_CloseCantUseKeyItemMessage),
        );
    }
}
fn DisplayDadsAdviceCannotUseItemMessage(taskId: u8, isUsingRegisteredKeyItemOnField: u8) {
    DisplayCannotUseItemMessage(
        taskId,
        isUsingRegisteredKeyItemOnField,
        crate::global::Link::table(&crate::data::strings::gText_DadsAdvice),
    );
}
fn DisplayCannotDismountBikeMessage(taskId: u8, isUsingRegisteredKeyItemOnField: u8) {
    DisplayCannotUseItemMessage(
        taskId,
        isUsingRegisteredKeyItemOnField,
        crate::global::Link::table(&crate::data::strings::gText_CantDismountBike),
    );
}
pub(crate) fn Task_CloseCantUseKeyItemMessage(taskId: u8) {
    ClearDialogWindowAndFrame(0, TRUE);
    DestroyTask(taskId);
    ScriptUnfreezeObjectEvents();
    UnlockPlayerFieldControls();
}
pub fn CheckIfItemIsTMHMOrEvolutionStone(itemId: u16) -> u8 {
    if GetItemFieldFunc(itemId) == Some(ItemUseOutOfBattle_TMHM as fn(u8)) {
        return ITEM_IS_TM_HM;
    } else if GetItemFieldFunc(itemId) == Some(ItemUseOutOfBattle_EvolutionStone as fn(u8)) {
        return ITEM_IS_EVOLUTION_STONE;
    } else {
        return ITEM_IS_OTHER;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
/// The mail shown from the Bag, with nothing written on it. (A local in the
/// original, which the mail screen went on reading after it was gone.)
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static BLANK_MAIL: crate::global::Global<Mail> = crate::global::Global::new(crate::c::zeroed());
pub(crate) fn CB2_CheckMail() {
    crate::gl!(BLANK_MAIL = zeroed());
    crate::gl!(BLANK_MAIL.itemId = gSpecialVar_ItemId.get());
    ReadMail(&BLANK_MAIL, Some(CB2_ReturnToBagMenuPocket), FALSE);
}
pub fn ItemUseOutOfBattle_Mail(taskId: u8) {
    crate::gl!((gBagMenu.r()).newScreenCallback = Some(CB2_CheckMail));
    Task_FadeAndCloseBagMenu(taskId);
}
pub fn ItemUseOutOfBattle_Bike(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut coordsY: i16 = 0;
    let mut coordsX: i16 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut coordsX),
        crate::global::Loan::of(&mut coordsY),
    );
    let behavior: u8 = MapGridGetMetatileBehaviorAt(coordsX as i32, coordsY as i32) as u8;
    if FlagGet(FLAG_SYS_CYCLING_ROAD) == TRUE
        || MetatileBehavior_IsVerticalRail(behavior) == TRUE
        || MetatileBehavior_IsHorizontalRail(behavior) == TRUE
        || MetatileBehavior_IsIsolatedVerticalRail(behavior) == TRUE
        || MetatileBehavior_IsIsolatedHorizontalRail(behavior) == TRUE
    {
        DisplayCannotDismountBikeMessage(taskId, *data.at(3) as u8);
    } else if Overworld_IsBikingAllowed() == TRUE as u32 && IsBikingDisallowedByPlayer() == 0 {
        crate::gl!(sItemUseOnFieldCB = Some(ItemUseOnFieldCB_Bike));
        SetUpItemUseOnFieldCallback(taskId);
    } else {
        DisplayDadsAdviceCannotUseItemMessage(taskId, *data.at(3) as u8);
    }
}
pub(crate) fn ItemUseOnFieldCB_Bike(taskId: u8) {
    if GetItemSecondaryId(gSpecialVar_ItemId.get()) == MACH_BIKE {
        GetOnOffBike(PLAYER_AVATAR_FLAG_MACH_BIKE);
    } else {
        GetOnOffBike(PLAYER_AVATAR_FLAG_ACRO_BIKE);
    }
    ScriptUnfreezeObjectEvents();
    UnlockPlayerFieldControls();
    DestroyTask(taskId);
}
fn CanFish() -> u32 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let tileBehavior: u16 = MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u16;
    if MetatileBehavior_IsWaterfall(tileBehavior as u8) != 0 {
        return FALSE as u32;
    }
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_UNDERWATER) != 0 {
        return FALSE as u32;
    }
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) == 0 {
        if IsPlayerFacingSurfableFishableWater() != 0 {
            return TRUE as u32;
        }
    } else {
        if MetatileBehavior_IsSurfableWaterOrUnderwater(tileBehavior as u8) != 0
            && MapGridGetCollisionAt(x as i32, y as i32) == 0
        {
            return TRUE as u32;
        }
        if MetatileBehavior_IsBridgeOverWaterNoEdge(tileBehavior as u8) == TRUE {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
pub fn ItemUseOutOfBattle_Rod(taskId: u8) {
    if CanFish() == TRUE as u32 {
        crate::gl!(sItemUseOnFieldCB = Some(ItemUseOnFieldCB_Rod));
        SetUpItemUseOnFieldCallback(taskId);
    } else {
        DisplayDadsAdviceCannotUseItemMessage(
            taskId,
            task_get(taskId, tUsingRegisteredKeyItem) as u8,
        );
    }
}
pub(crate) fn ItemUseOnFieldCB_Rod(taskId: u8) {
    StartFishing(GetItemSecondaryId(gSpecialVar_ItemId.get()));
    DestroyTask(taskId);
}
pub fn ItemUseOutOfBattle_Itemfinder(var: u8) {
    IncrementGameStat(GAME_STAT_USED_ITEMFINDER);
    crate::gl!(sItemUseOnFieldCB = Some(ItemUseOnFieldCB_Itemfinder));
    SetUpItemUseOnFieldCallback(var);
}
pub(crate) fn ItemUseOnFieldCB_Itemfinder(taskId: u8) {
    if ItemfinderCheckForHiddenItems(crate::gl!(gMapHeader.events).r(), taskId) == TRUE {
        task_set_func(taskId, Some(Task_UseItemfinder));
    } else {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_ItemFinderNothing),
            Some(Task_CloseItemfinderMessage),
        );
    }
}
pub(crate) fn Task_UseItemfinder(taskId: u8) {
    let mut playerDir: u8 = 0;
    let mut playerDirToItem: u8 = 0;
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(3) == 0 {
        if *data.at(4) == 4 {
            playerDirToItem = GetDirectionToHiddenItem(*data, *data.at(1));
            if playerDirToItem != DIR_NONE {
                PlayerFaceHiddenItem(sClockwiseDirections[playerDirToItem as i32 - 1]);
                task_set_func(taskId, Some(Task_HiddenItemNearby));
            } else {
                playerDir = GetPlayerFacingDirection();
                for i in 0..4u8 {
                    if playerDir == sClockwiseDirections[i] {
                        *data.at(5) = (i as i16 + 1) & 3;
                    }
                }
                task_set_func(taskId, Some(Task_StandingOnHiddenItem));
                *data.at(3) = 0;
                *data.at(2) = 0;
            }
            return;
        }
        PlaySE(SE_ITEMFINDER);
        *data.at(4) += 1;
    }
    *data.at(3) = (*data.at(3) + 1) & 0x1F;
}
pub(crate) fn Task_CloseItemfinderMessage(taskId: u8) {
    ClearDialogWindowAndFrame(0, TRUE);
    ScriptUnfreezeObjectEvents();
    UnlockPlayerFieldControls();
    DestroyTask(taskId);
}
fn ItemfinderCheckForHiddenItems(events: &crate::global::Global<MapEvents>, taskId: u8) -> u8 {
    let mut playerX: i16 = 0;
    let mut playerY: i16 = 0;
    let mut distanceX: i16 = 0;
    let mut distanceY: i16 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut playerX),
        crate::global::Loan::of(&mut playerY),
    );
    task_set(taskId, tItemFound, FALSE as i16);
    let mut i: i16 = 0;
    while i < crate::gl!(events.bgEventCount) as i16 {
        if crate::gl!((crate::gl!(events.bgEvents).at(i).r()).kind) == BG_EVENT_HIDDEN_ITEM
            && FlagGet(
                crate::gl!(
                    (crate::gl!(events.bgEvents).at(i).r())
                        .bgUnion
                        .hiddenItem
                        .hiddenItemId
                ) + FLAG_HIDDEN_ITEMS_START,
            ) == 0
        {
            distanceX = crate::gl!((crate::gl!(events.bgEvents).at(i).r()).x) as i16
                + MAP_OFFSET as i16
                - playerX;
            distanceY = crate::gl!((crate::gl!(events.bgEvents).at(i).r()).y) as i16
                + MAP_OFFSET as i16
                - playerY;
            if (-7..=7).contains(&distanceX) && (-5..=5).contains(&distanceY) {
                SetDistanceOfClosestHiddenItem(taskId, distanceX, distanceY);
            }
        }
        i += 1;
    }
    CheckForHiddenItemsInMapConnection(taskId);
    if task_get(taskId, tItemFound) == TRUE as i16 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IsHiddenItemPresentAtCoords(events: &crate::global::Global<MapEvents>, x: i16, y: i16) -> u8 {
    let bgEventCount: u8 = crate::gl!(events.bgEventCount);
    let bgEvent: crate::global::Loan<'_, BgEvent> = crate::gl!(events.bgEvents);
    for i in 0..(bgEventCount as i32) {
        if (*bgEvent.at(i)).kind == BG_EVENT_HIDDEN_ITEM
            && x as i32 == (*bgEvent.at(i)).x as i32
            && y as i32 == (*bgEvent.at(i)).y as i32
        {
            if FlagGet(
                {
                    /* SAFETY: the game is the only user, as in C. */
                    (*bgEvent.at(i)).bgUnion.hiddenItem().hiddenItemId
                } + FLAG_HIDDEN_ITEMS_START,
            ) == 0
            {
                return TRUE;
            } else {
                return FALSE;
            }
        }
    }
    FALSE
}
fn IsHiddenItemPresentInConnection(
    connection: &crate::global::Global<MapConnection>,
    x: i32,
    y: i32,
) -> u8 {
    let mut connectionX: i16 = 0;
    let mut connectionY: i16 = 0;
    let connectionHeader: &crate::global::Global<MapHeader> =
        (GetMapHeaderFromConnection(connection)).r();
    match crate::gl!(connection.direction) {
        CONNECTION_NORTH => {
            connectionX = x as i16 - 7 - crate::gl!(connection.offset) as i16;
            connectionY = crate::gl!((crate::gl!(connectionHeader.mapLayout).r()).height) as i16
                + (y as i16 - 7);
        }
        CONNECTION_SOUTH => {
            connectionX = x as i16 - 7 - crate::gl!(connection.offset) as i16;
            connectionY =
                y as i16 - 7 - crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).height) as i16;
        }
        CONNECTION_WEST => {
            connectionX = crate::gl!((crate::gl!(connectionHeader.mapLayout).r()).width) as i16
                + (x as i16 - 7);
            connectionY = y as i16 - 7 - crate::gl!(connection.offset) as i16;
        }
        CONNECTION_EAST => {
            connectionX =
                x as i16 - 7 - crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).width) as i16;
            connectionY = y as i16 - 7 - crate::gl!(connection.offset) as i16;
        }
        _ => {
            return FALSE;
        }
    }
    IsHiddenItemPresentAtCoords(
        crate::gl!(connectionHeader.events).r(),
        connectionX,
        connectionY,
    )
}
fn CheckForHiddenItemsInMapConnection(taskId: u8) {
    let mut playerX: i16 = 0;
    let mut playerY: i16 = 0;
    let mut y: i16 = 0;
    let width: i16 =
        crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).width) as i16 + MAP_OFFSET as i16;
    let height: i16 =
        crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).height) as i16 + MAP_OFFSET as i16;
    let var1: i16 = MAP_OFFSET as i16;
    let var2: i16 = MAP_OFFSET as i16;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut playerX),
        crate::global::Loan::of(&mut playerY),
    );
    let mut x: i16 = playerX - 7;
    while x as i32 <= playerX as i32 + 7 {
        y = playerY - 5;
        while y as i32 <= playerY as i32 + 5 {
            if var1 > x || x >= width || var2 > y || y >= height {
                let conn: crate::global::Loan<'_, MapConnection> = GetMapConnectionAtPos(x, y);
                if !conn.is_null()
                    && IsHiddenItemPresentInConnection(conn.r(), x as i32, y as i32) == TRUE
                {
                    SetDistanceOfClosestHiddenItem(taskId, x - playerX, y - playerY);
                }
            }
            y += 1;
        }
        x += 1;
    }
}
fn SetDistanceOfClosestHiddenItem(taskId: u8, itemDistanceX: i16, itemDistanceY: i16) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut oldItemAbsX: i16 = 0;
    let mut oldItemAbsY: i16 = 0;
    let mut newItemAbsX: i16 = 0;
    let mut newItemAbsY: i16 = 0;
    if *data.at(2) == FALSE as i16 {
        *data = itemDistanceX;
        *data.at(1) = itemDistanceY;
        *data.at(2) = TRUE as i16;
        return;
    }
    if *data < 0 {
        oldItemAbsX = *data * -1;
    } else {
        oldItemAbsX = *data;
    }
    if *data.at(1) < 0 {
        oldItemAbsY = *data.at(1) * -1;
    } else {
        oldItemAbsY = *data.at(1);
    }
    if itemDistanceX < 0 {
        newItemAbsX = -itemDistanceX;
    } else {
        newItemAbsX = itemDistanceX;
    }
    if itemDistanceY < 0 {
        newItemAbsY = -itemDistanceY;
    } else {
        newItemAbsY = itemDistanceY;
    }
    if oldItemAbsX as i32 + oldItemAbsY as i32 > newItemAbsX as i32 + newItemAbsY as i32 {
        *data = itemDistanceX;
        *data.at(1) = itemDistanceY;
    } else if oldItemAbsX as i32 + oldItemAbsY as i32 == newItemAbsX as i32 + newItemAbsY as i32
        && (oldItemAbsY > newItemAbsY || oldItemAbsY == newItemAbsY && *data.at(1) < itemDistanceY)
    {
        *data = itemDistanceX;
        *data.at(1) = itemDistanceY;
    }
}
fn GetDirectionToHiddenItem(itemDistanceX: i16, itemDistanceY: i16) -> u8 {
    let mut absX: i16 = 0;
    let mut absY: i16 = 0;
    if itemDistanceX == 0 && itemDistanceY == 0 {
        return DIR_NONE;
    }
    if itemDistanceX < 0 {
        absX = -itemDistanceX;
    } else {
        absX = itemDistanceX;
    }
    if itemDistanceY < 0 {
        absY = -itemDistanceY;
    } else {
        absY = itemDistanceY;
    }
    if absX > absY {
        if itemDistanceX < 0 {
            return DIR_EAST;
        } else {
            return DIR_NORTH;
        }
    } else if absX < absY {
        if itemDistanceY < 0 {
            return DIR_SOUTH;
        } else {
            return DIR_WEST;
        }
    } else if absX == absY {
        if itemDistanceY < 0 {
            return DIR_SOUTH;
        } else {
            return DIR_WEST;
        }
    } else {
        return DIR_NONE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PlayerFaceHiddenItem(direction: u8) {
    ObjectEventClearHeldMovementIfFinished({
        let gl_i0 = GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0);
        crate::gl!(&gObjectEvents[gl_i0])
    });
    ObjectEventClearHeldMovement({
        let gl_i1 = GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0);
        crate::gl!(&gObjectEvents[gl_i1])
    });
    UnfreezeObjectEvent({
        let gl_i2 = GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0);
        crate::gl!(&gObjectEvents[gl_i2])
    });
    PlayerTurnInPlace(direction);
}
pub(crate) fn Task_HiddenItemNearby(taskId: u8) {
    if ObjectEventCheckHeldMovementStatus({
        let gl_i3 = GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0);
        crate::gl!(&gObjectEvents[gl_i3])
    }) == TRUE
    {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_ItemFinderNearby),
            Some(Task_CloseItemfinderMessage),
        );
    }
}
pub(crate) fn Task_StandingOnHiddenItem(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if ObjectEventCheckHeldMovementStatus({
        let gl_i4 = GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0);
        crate::gl!(&gObjectEvents[gl_i4])
    }) == TRUE
        || *data.at(2) == FALSE as i16
    {
        PlayerFaceHiddenItem(sClockwiseDirections[*data.at(5)]);
        *data.at(2) = TRUE as i16;
        *data.at(5) = (*data.at(5) + 1) & 3;
        *data.at(3) += 1;
        if *data.at(3) == 4 {
            DisplayItemMessageOnField(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_ItemFinderOnTop),
                Some(Task_CloseItemfinderMessage),
            );
        }
    }
}
pub fn ItemUseOutOfBattle_PokeblockCase(taskId: u8) {
    if MenuHelpers_IsLinkActive() == TRUE {
        DisplayDadsAdviceCannotUseItemMessage(
            taskId,
            task_get(taskId, tUsingRegisteredKeyItem) as u8,
        );
    } else if task_get(taskId, tUsingRegisteredKeyItem) != TRUE as i16 {
        crate::gl!((gBagMenu.r()).newScreenCallback = Some(CB2_OpenPokeblockFromBag));
        Task_FadeAndCloseBagMenu(taskId);
    } else {
        crate::gl!(gFieldCallback = Some(FieldCB_ReturnToFieldNoScript));
        FadeScreen(FADE_TO_BLACK, 0);
        task_set_func(taskId, Some(Task_OpenRegisteredPokeblockCase));
    }
}
pub(crate) fn CB2_OpenPokeblockFromBag() {
    OpenPokeblockCase(PBLOCK_CASE_FIELD, Some(CB2_ReturnToBagMenuPocket));
}
pub(crate) fn Task_OpenRegisteredPokeblockCase(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        CleanupOverworldWindowsAndTilemaps();
        OpenPokeblockCase(PBLOCK_CASE_FIELD, Some(CB2_ReturnToField));
        DestroyTask(taskId);
    }
}
pub fn ItemUseOutOfBattle_CoinCase(taskId: u8) {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetCoins() as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_CoinCase),
    );
    if task_get(taskId, tUsingRegisteredKeyItem) == 0 {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(CloseItemMessage),
        );
    } else {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(Task_CloseCantUseKeyItemMessage),
        );
    }
}
pub fn ItemUseOutOfBattle_PowderJar(taskId: u8) {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetBerryPowder() as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        5,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_PowderQty),
    );
    if task_get(taskId, tUsingRegisteredKeyItem) == 0 {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(CloseItemMessage),
        );
    } else {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(Task_CloseCantUseKeyItemMessage),
        );
    }
}
pub fn ItemUseOutOfBattle_Berry(taskId: u8) {
    if IsPlayerFacingEmptyBerryTreePatch() == TRUE {
        crate::gl!(sItemUseOnFieldCB = Some(ItemUseOnFieldCB_Berry));
        crate::gl!(gFieldCallback = Some(FieldCB_UseItemOnField));
        crate::gl!((gBagMenu.r()).newScreenCallback = Some(CB2_ReturnToField));
        Task_FadeAndCloseBagMenu(taskId);
    } else {
        GetItemFieldFunc(gSpecialVar_ItemId.get()).unwrap_or_else(|| crate::c::missing())(taskId);
    }
}
pub(crate) fn ItemUseOnFieldCB_Berry(taskId: u8) {
    RemoveBagItem(gSpecialVar_ItemId.get(), 1);
    LockPlayerFieldControls();
    ScriptContext_SetupScript(crate::label!(BerryTree_EventScript_ItemUsePlantBerry));
    DestroyTask(taskId);
}
pub fn ItemUseOutOfBattle_WailmerPail(taskId: u8) {
    if TryToWaterSudowoodo() == TRUE {
        crate::gl!(sItemUseOnFieldCB = Some(ItemUseOnFieldCB_WailmerPailSudowoodo));
        SetUpItemUseOnFieldCallback(taskId);
    } else if TryToWaterBerryTree() == TRUE {
        crate::gl!(sItemUseOnFieldCB = Some(ItemUseOnFieldCB_WailmerPailBerry));
        SetUpItemUseOnFieldCallback(taskId);
    } else {
        DisplayDadsAdviceCannotUseItemMessage(
            taskId,
            task_get(taskId, tUsingRegisteredKeyItem) as u8,
        );
    }
}
pub(crate) fn ItemUseOnFieldCB_WailmerPailBerry(taskId: u8) {
    LockPlayerFieldControls();
    ScriptContext_SetupScript(crate::label!(BerryTree_EventScript_ItemUseWailmerPail));
    DestroyTask(taskId);
}
fn TryToWaterSudowoodo() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let elevation: u8 = PlayerGetElevation();
    let objId: u8 = GetObjectEventIdByPosition(x as u16, y as u16, elevation);
    if objId == OBJECT_EVENTS_COUNT
        || crate::gl!(gObjectEvents[objId].graphicsId) != OBJ_EVENT_GFX_SUDOWOODO
    {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn ItemUseOnFieldCB_WailmerPailSudowoodo(taskId: u8) {
    LockPlayerFieldControls();
    ScriptContext_SetupScript(crate::label!(
        BattleFrontier_OutsideEast_EventScript_WaterSudowoodo
    ));
    DestroyTask(taskId);
}
pub fn ItemUseOutOfBattle_Medicine(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_Medicine));
    SetUpItemUseCallback(taskId);
}
pub fn ItemUseOutOfBattle_ReduceEV(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_ReduceEV));
    SetUpItemUseCallback(taskId);
}
pub fn ItemUseOutOfBattle_SacredAsh(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_SacredAsh));
    SetUpItemUseCallback(taskId);
}
pub fn ItemUseOutOfBattle_PPRecovery(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_PPRecovery));
    SetUpItemUseCallback(taskId);
}
pub fn ItemUseOutOfBattle_PPUp(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_PPUp));
    SetUpItemUseCallback(taskId);
}
pub fn ItemUseOutOfBattle_RareCandy(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_RareCandy));
    SetUpItemUseCallback(taskId);
}
pub fn ItemUseOutOfBattle_TMHM(taskId: u8) {
    if gSpecialVar_ItemId.get() >= ITEM_HM01 {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_BootedUpHM),
            Some(BootUpSoundTMHM),
        );
    } else {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_BootedUpTM),
            Some(BootUpSoundTMHM),
        );
    }
}
pub(crate) fn BootUpSoundTMHM(taskId: u8) {
    PlaySE(SE_PC_LOGIN);
    task_set_func(taskId, Some(Task_ShowTMHMContainedMessage));
}
pub(crate) fn Task_ShowTMHMContainedMessage(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[ItemIdToBattleMoveId(gSpecialVar_ItemId.get())],
            ),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_TMHMContainedVar1),
        );
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(UseTMHMYesNo),
        );
    }
}
pub(crate) fn UseTMHMYesNo(taskId: u8) {
    BagMenu_YesNo(
        taskId,
        ITEMWIN_YESNO_HIGH,
        crate::global::Rom::of(&*sUseTMHMYesNoFuncTable).link().r(),
    );
}
pub(crate) fn UseTMHM(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_TMHM));
    SetUpItemUseCallback(taskId);
}
fn RemoveUsedItem() {
    RemoveBagItem(gSpecialVar_ItemId.get(), 1);
    CopyItemName(
        gSpecialVar_ItemId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_PlayerUsedVar2),
    );
    if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
        UpdatePocketItemList(GetItemPocket(gSpecialVar_ItemId.get()));
        UpdatePocketListPosition(GetItemPocket(gSpecialVar_ItemId.get()));
    } else {
        UpdatePyramidBagList();
        UpdatePyramidBagCursorPos();
    }
}
pub fn ItemUseOutOfBattle_Repel(taskId: u8) {
    if VarGet(VAR_REPEL_STEP_COUNT) == 0 {
        task_set_func(taskId, Some(Task_StartUseRepel));
    } else if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_RepelEffectsLingered),
            Some(CloseItemMessage),
        );
    } else {
        DisplayItemMessageInBattlePyramid(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_RepelEffectsLingered),
            Some(Task_CloseBattlePyramidBagMessage),
        );
    }
}
pub(crate) fn Task_StartUseRepel(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if ({
        *data.at(8) += 1;
        *data.at(8)
    }) > 7
    {
        *data.at(8) = 0;
        PlaySE(SE_REPEL as u16);
        task_set_func(taskId, Some(Task_UseRepel));
    }
}
pub(crate) fn Task_UseRepel(taskId: u8) {
    if IsSEPlaying() == 0 {
        VarSet(
            VAR_REPEL_STEP_COUNT,
            GetItemHoldEffectParam(gSpecialVar_ItemId.get()) as u16,
        );
        RemoveUsedItem();
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
            DisplayItemMessage(
                taskId,
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(CloseItemMessage),
            );
        } else {
            DisplayItemMessageInBattlePyramid(
                taskId,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(Task_CloseBattlePyramidBagMessage),
            );
        }
    }
}
pub(crate) fn Task_UsedBlackWhiteFlute(taskId: u8) {
    if ({
        task_set(taskId, 8, task_get(taskId, 8) + 1);
        task_get(taskId, 8)
    }) > 7
    {
        PlaySE(SE_GLASS_FLUTE);
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
            DisplayItemMessage(
                taskId,
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(CloseItemMessage),
            );
        } else {
            DisplayItemMessageInBattlePyramid(
                taskId,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(Task_CloseBattlePyramidBagMessage),
            );
        }
    }
}
pub fn ItemUseOutOfBattle_BlackWhiteFlute(taskId: u8) {
    CopyItemName(
        gSpecialVar_ItemId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    if gSpecialVar_ItemId.get() == ITEM_WHITE_FLUTE {
        FlagSet(FLAG_SYS_ENC_UP_ITEM);
        FlagClear(FLAG_SYS_ENC_DOWN_ITEM);
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_UsedVar2WildLured),
        );
    } else {
        FlagSet(FLAG_SYS_ENC_DOWN_ITEM);
        FlagClear(FLAG_SYS_ENC_UP_ITEM);
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::table(&crate::data::strings::gText_UsedVar2WildRepelled),
        );
    }
    task_set(taskId, 8, 0);
    task_set_func(taskId, Some(Task_UsedBlackWhiteFlute));
}
#[unsafe(no_mangle)]
pub fn Task_UseDigEscapeRopeOnField(taskId: u8) {
    ResetInitialPlayerAvatarState();
    StartEscapeRopeFieldEffect();
    DestroyTask(taskId);
}
pub(crate) fn ItemUseOnFieldCB_EscapeRope(taskId: u8) {
    Overworld_ResetStateAfterDigEscRope();
    RemoveUsedItem();
    task_set(taskId, 0, 0);
    DisplayItemMessageOnField(
        taskId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(Task_UseDigEscapeRopeOnField),
    );
}
#[unsafe(no_mangle)]
pub fn CanUseDigOrEscapeRopeOnCurMap() -> u8 {
    if crate::gl!(gMapHeader.allowEscaping()) != 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ItemUseOutOfBattle_EscapeRope(taskId: u8) {
    if CanUseDigOrEscapeRopeOnCurMap() == TRUE {
        crate::gl!(sItemUseOnFieldCB = Some(ItemUseOnFieldCB_EscapeRope));
        SetUpItemUseOnFieldCallback(taskId);
    } else {
        DisplayDadsAdviceCannotUseItemMessage(
            taskId,
            task_get(taskId, tUsingRegisteredKeyItem) as u8,
        );
    }
}
pub fn ItemUseOutOfBattle_EvolutionStone(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_EvolutionStone));
    SetUpItemUseCallback(taskId);
}
pub fn ItemUseInBattle_PokeBall(taskId: u8) {
    if IsPlayerPartyAndPokemonStorageFull() == FALSE {
        RemoveBagItem(gSpecialVar_ItemId.get(), 1);
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
            Task_FadeAndCloseBagMenu(taskId);
        } else {
            CloseBattlePyramidBag(taskId);
        }
    } else if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_BoxFull),
            Some(CloseItemMessage),
        );
    } else {
        DisplayItemMessageInBattlePyramid(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_BoxFull),
            Some(Task_CloseBattlePyramidBagMessage),
        );
    }
}
pub(crate) fn Task_CloseStatIncreaseMessage(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
            Task_FadeAndCloseBagMenu(taskId);
        } else {
            CloseBattlePyramidBag(taskId);
        }
    }
}
pub(crate) fn Task_UseStatIncreaseItem(taskId: u8) {
    if ({
        task_set(taskId, 8, task_get(taskId, 8) + 1);
        task_get(taskId, 8)
    }) > 7
    {
        PlaySE(SE_USE_ITEM);
        RemoveBagItem(gSpecialVar_ItemId.get(), 1);
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
            DisplayItemMessage(
                taskId,
                FONT_NORMAL,
                UseStatIncreaseItem(gSpecialVar_ItemId.get()),
                Some(Task_CloseStatIncreaseMessage),
            );
        } else {
            DisplayItemMessageInBattlePyramid(
                taskId,
                UseStatIncreaseItem(gSpecialVar_ItemId.get()),
                Some(Task_CloseStatIncreaseMessage),
            );
        }
    }
}
pub fn ItemUseInBattle_StatIncrease(taskId: u8) {
    let partyId: u16 = {
        let gl_i0 = gBattlerInMenuId.get();
        crate::gl!(gBattlerPartyIndexes[gl_i0])
    };
    if ExecuteTableBasedItemEffect(
        crate::gl!(&gPlayerParty[partyId]),
        gSpecialVar_ItemId.get(),
        partyId as u8,
        0,
    ) != 0
    {
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
            DisplayItemMessage(
                taskId,
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
                Some(CloseItemMessage),
            );
        } else {
            DisplayItemMessageInBattlePyramid(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_WontHaveEffect),
                Some(Task_CloseBattlePyramidBagMessage),
            );
        }
    } else {
        task_set_func(taskId, Some(Task_UseStatIncreaseItem));
        task_set(taskId, 8, 0);
    }
}
fn ItemUseInBattle_ShowPartyMenu(taskId: u8) {
    if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
        crate::gl!((gBagMenu.r()).newScreenCallback = Some(ChooseMonForInBattleItem));
        Task_FadeAndCloseBagMenu(taskId);
    } else {
        crate::gl!((gPyramidBagMenu.r()).newScreenCallback = Some(ChooseMonForInBattleItem));
        CloseBattlePyramidBag(taskId);
    }
}
pub fn ItemUseInBattle_Medicine(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_Medicine));
    ItemUseInBattle_ShowPartyMenu(taskId);
}
pub fn ItemUseInBattle_SacredAsh(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_SacredAsh));
    ItemUseInBattle_ShowPartyMenu(taskId);
}
pub fn ItemUseInBattle_PPRecovery(taskId: u8) {
    crate::gl!(gItemUseCB = Some(ItemUseCB_PPRecovery));
    ItemUseInBattle_ShowPartyMenu(taskId);
}
pub fn ItemUseInBattle_Escape(taskId: u8) {
    if gBattleTypeFlags.get() & BATTLE_TYPE_TRAINER == FALSE as u32 {
        RemoveUsedItem();
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
            DisplayItemMessage(
                taskId,
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(Task_FadeAndCloseBagMenu),
            );
        } else {
            DisplayItemMessageInBattlePyramid(
                taskId,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(CloseBattlePyramidBag),
            );
        }
    } else {
        DisplayDadsAdviceCannotUseItemMessage(
            taskId,
            task_get(taskId, tUsingRegisteredKeyItem) as u8,
        );
    }
}
pub fn ItemUseOutOfBattle_EnigmaBerry(taskId: u8) {
    match GetItemEffectType(gSpecialVar_ItemId.get()) {
        ITEM_EFFECT_HEAL_HP
        | ITEM_EFFECT_CURE_POISON
        | ITEM_EFFECT_CURE_SLEEP
        | ITEM_EFFECT_CURE_BURN
        | ITEM_EFFECT_CURE_FREEZE
        | ITEM_EFFECT_CURE_PARALYSIS
        | ITEM_EFFECT_CURE_ALL_STATUS
        | ITEM_EFFECT_ATK_EV
        | ITEM_EFFECT_HP_EV
        | ITEM_EFFECT_SPATK_EV
        | ITEM_EFFECT_SPDEF_EV
        | ITEM_EFFECT_SPEED_EV
        | ITEM_EFFECT_DEF_EV => {
            task_set(taskId, tEnigmaBerryType, ITEM_USE_PARTY_MENU);
            ItemUseOutOfBattle_Medicine(taskId);
        }
        ITEM_EFFECT_SACRED_ASH => {
            task_set(taskId, tEnigmaBerryType, ITEM_USE_PARTY_MENU);
            ItemUseOutOfBattle_SacredAsh(taskId);
        }
        ITEM_EFFECT_RAISE_LEVEL => {
            task_set(taskId, tEnigmaBerryType, ITEM_USE_PARTY_MENU);
            ItemUseOutOfBattle_RareCandy(taskId);
        }
        ITEM_EFFECT_PP_UP | ITEM_EFFECT_PP_MAX => {
            task_set(taskId, tEnigmaBerryType, ITEM_USE_PARTY_MENU);
            ItemUseOutOfBattle_PPUp(taskId);
        }
        ITEM_EFFECT_HEAL_PP => {
            task_set(taskId, tEnigmaBerryType, ITEM_USE_PARTY_MENU);
            ItemUseOutOfBattle_PPRecovery(taskId);
        }
        _ => {
            task_set(taskId, tEnigmaBerryType, ITEM_USE_BAG_MENU);
            ItemUseOutOfBattle_CannotUse(taskId);
        }
    }
}
pub fn ItemUseInBattle_EnigmaBerry(taskId: u8) {
    match GetItemEffectType(gSpecialVar_ItemId.get()) {
        ITEM_EFFECT_X_ITEM => {
            ItemUseInBattle_StatIncrease(taskId);
        }
        ITEM_EFFECT_HEAL_HP
        | ITEM_EFFECT_CURE_POISON
        | ITEM_EFFECT_CURE_SLEEP
        | ITEM_EFFECT_CURE_BURN
        | ITEM_EFFECT_CURE_FREEZE
        | ITEM_EFFECT_CURE_PARALYSIS
        | ITEM_EFFECT_CURE_ALL_STATUS
        | ITEM_EFFECT_CURE_CONFUSION
        | ITEM_EFFECT_CURE_INFATUATION => {
            ItemUseInBattle_Medicine(taskId);
        }
        ITEM_EFFECT_HEAL_PP => {
            ItemUseInBattle_PPRecovery(taskId);
        }
        _ => {
            ItemUseOutOfBattle_CannotUse(taskId);
        }
    }
}
pub fn ItemUseOutOfBattle_CannotUse(taskId: u8) {
    DisplayDadsAdviceCannotUseItemMessage(taskId, task_get(taskId, tUsingRegisteredKeyItem) as u8);
}
