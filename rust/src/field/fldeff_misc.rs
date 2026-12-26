//! Translated from `src/fldeff_misc.c` by tools/rustport/c2rs.py.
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
    unused_variables
)]

use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{VarGet, VarSet};
use crate::event_object_movement::{
    GetMapCoordsFromSpritePos, GetWalkInPlaceNormalMovementAction,
    ObjectEventClearHeldMovementIfFinished, ObjectEventIsMovementOverridden,
    ObjectEventSetHeldMovement, SetSpritePosToOffsetMapCoords,
};
use crate::ffi::gSpecialVar_Result;
use crate::field_camera::CurrentMapDrawMetatileAt;
use crate::field_effect::{
    FieldEffectActiveListRemove, FieldEffectStart, FieldEffectStop, gFieldEffectArguments,
};
use crate::field_player_avatar::{
    GetPlayerAvatarFlags, GetPlayerFacingDirection, GetXYCoordsOneStepInFrontOfPlayer,
    SetPlayerAvatarTransitionFlags, SetPlayerAvatarWatering, gObjectEvents, gPlayerAvatar,
};
use crate::fieldmap::{
    MapGridGetMetatileBehaviorAt, MapGridGetMetatileIdAt, MapGridSetMetatileIdAt, gMapHeader,
};
use crate::fldeff_rocksmash::CreateFieldMoveTask;
use crate::gpu_regs::{ClearGpuRegBits, GetGpuReg, SetGpuReg, SetGpuRegBits};
use crate::metatile_behavior::{
    MetatileBehavior_IsSecretBaseCave, MetatileBehavior_IsSecretBaseShrub,
    MetatileBehavior_IsSecretBaseTree,
};
use crate::overworld::gFieldCallback2;
use crate::palette::BlendPalettes;
use crate::palette::gPlttBufferFaded;
use crate::party_menu::{
    FieldCallback_PrepareFadeInFromMenu, GetCursorSelectionMonId, gPostMenuFieldCallback,
};
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable};
use crate::secret_base::{
    CheckPlayerHasSecretBase, CurMapIsSecretBase, SetCurSecretBaseIdFromPosition,
    ToggleSecretBaseEntranceMetatile, TrySetCurSecretBaseIndex,
};
use crate::sound::PlaySE;
#[allow(unused_imports)]
use crate::sprite::CreateSprite;
use crate::sprite::CreateSpriteAtEnd;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpritePalette;
use crate::sprite::gSprites;
use crate::string_util::{gStringVar1, gStringVar2};
use crate::task::DestroyTask;
use crate::task::{gTasks, task_func, task_get, task_set, task_set_func};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ConvertIntToDecimalStringN` with this module's view of its types.
#[inline]
fn ConvertIntToDecimalStringN<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: i32,
    a2: i32,
    a3: u8,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::ConvertIntToDecimalStringN(a0 as _, a1, a2, a3).cast()
}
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
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Link<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0.rom().cast());
    }
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'_, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
// The C's names for task and sprite data slots.
const tMetatileID: usize = 0;
const tX: usize = 0;
const tHorzIncrement: usize = 1;
const tY: usize = 1;
const tVertIncrement: usize = 2;
const tWinLeft: usize = 3;
const tWinRight: usize = 4;
const tWinTop: usize = 5;
const tWinBottom: usize = 6;
const tBlendCnt: usize = 7;
const tBlendY: usize = 8;
// Data tables (translate with cdata.py): sSecretPowerCave_Gfx sFiller sSecretPowerCave_Pal sSecretPowerShrub_Gfx sSecretPowerTree_Gfx sSecretPowerPlant_Pal sSandPillar0_Gfx sSandPillar1_Gfx sSandPillar2_Gfx sOam_SecretPower sAnim_SecretPowerCave sAnim_VineDropLeft sAnim_VineRiseLeft sAnim_VineDropRight sAnim_VineRiseRight sAnim_SecretPowerShrub sAnimTable_SecretPowerCave sAnimTable_SecretPowerTree sAnimTable_SecretPowerShrub sPicTable_SecretPowerCave sPicTable_SecretPowerTree sPicTable_SecretPowerShrub sSpriteTemplate_SecretPowerCave sSpriteTemplate_SecretPowerTree sSpriteTemplate_SecretPowerShrub gSpritePalette_SecretPower_Cave gSpritePalette_SecretPower_Plant sOam_SandPillar sAnim_SandPillar sAnimTable_SandPillar sPicTable_SandPillar sSpriteTemplate_SandPillar gSpritePalette_SandPillar sRecordMixLights_Gfx sRecordMixLights_Pal sPicTable_RecordMixLights sSpritePalette_RecordMixLights sAnim_RecordMixLights sAnimTable_RecordMixLights sSpriteTemplate_RecordMixLights

static sSpritePalette_RecordMixLights: Table<SpritePalette> =
    Table::of(&crate::data::fldeff_misc::sSpritePalette_RecordMixLights);
static sSpriteTemplate_RecordMixLights: Table<SpriteTemplate> =
    Table::of(&crate::data::fldeff_misc::sSpriteTemplate_RecordMixLights);
static sSpriteTemplate_SandPillar: Table<SpriteTemplate> =
    Table::of(&crate::data::fldeff_misc::sSpriteTemplate_SandPillar);
static sSpriteTemplate_SecretPowerCave: Table<SpriteTemplate> =
    Table::of(&crate::data::fldeff_misc::sSpriteTemplate_SecretPowerCave);
static sSpriteTemplate_SecretPowerShrub: Table<SpriteTemplate> =
    Table::of(&crate::data::fldeff_misc::sSpriteTemplate_SecretPowerShrub);
static sSpriteTemplate_SecretPowerTree: Table<SpriteTemplate> =
    Table::of(&crate::data::fldeff_misc::sSpriteTemplate_SecretPowerTree);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPlayerFacingPosition: crate::global::Global<MapPosition> =
    crate::global::Global::new(zeroed());

pub fn ComputerScreenOpenEffect(increment: u16, unused: u16, priority: u8) {
    CreateComputerScreenEffectTask(
        Some(Task_ComputerScreenOpenEffect),
        increment,
        unused,
        priority,
    );
}
pub fn ComputerScreenCloseEffect(increment: u16, unused: u16, priority: u8) {
    CreateComputerScreenEffectTask(
        Some(Task_ComputerScreenCloseEffect),
        increment,
        unused,
        priority,
    );
}
pub fn IsComputerScreenOpenEffectActive() -> u8 {
    FuncIsActiveTask(Some(Task_ComputerScreenOpenEffect))
}
pub fn IsComputerScreenCloseEffectActive() -> u8 {
    FuncIsActiveTask(Some(Task_ComputerScreenCloseEffect))
}
fn CreateComputerScreenEffectTask(func: Option<fn(u8)>, increment: u16, unused: u16, priority: u8) {
    let taskId: u8 = CreateTask(func, priority);
    task_set(taskId, 0, 0);
    task_set(
        taskId,
        tHorzIncrement,
        (if increment == 0 { 16 } else { increment as i32 }) as i16,
    );
    task_set(
        taskId,
        tVertIncrement,
        (if increment == 0 { 20 } else { increment as i32 }) as i16,
    );
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn Task_ComputerScreenOpenEffect(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[tWinLeft] = 120);
            crate::gl!(task.data[tWinRight] = 120);
            crate::gl!(task.data[tWinTop] = 80);
            crate::gl!(task.data[tWinBottom] = 81);
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
            SetGpuReg(
                REG_OFFSET_WIN0H,
                (crate::gl!(task.data[tWinLeft]) as u16) << 8
                    | crate::gl!(task.data[tWinRight]) as u16,
            );
            SetGpuReg(
                REG_OFFSET_WIN0V,
                (crate::gl!(task.data[tWinTop]) as u16) << 8
                    | crate::gl!(task.data[tWinBottom]) as u16,
            );
            SetGpuReg(REG_OFFSET_WININ, 63);
            SetGpuReg(REG_OFFSET_WINOUT, 0);
        }
        1 => {
            crate::gl!(task.data[tBlendCnt] = GetGpuReg(REG_OFFSET_BLDCNT) as i16);
            crate::gl!(task.data[tBlendY] = GetGpuReg(REG_OFFSET_BLDY) as i16);
            SetGpuReg(REG_OFFSET_BLDCNT, 191);
            SetGpuReg(REG_OFFSET_BLDY, 16);
        }
        2 => {
            crate::gl!(task.data[tWinLeft] -= crate::gl!(task.data[tHorzIncrement]));
            crate::gl!(task.data[tWinRight] += crate::gl!(task.data[tHorzIncrement]));
            if crate::gl!(task.data[tWinLeft]) < 1 || crate::gl!(task.data[tWinRight]) > 239 {
                crate::gl!(task.data[tWinLeft] = 0);
                crate::gl!(task.data[tWinRight] = DISPLAY_WIDTH as i16);
                SetGpuReg(REG_OFFSET_BLDY, 0);
                SetGpuReg(REG_OFFSET_BLDCNT, crate::gl!(task.data[tBlendCnt]) as u16);
                BlendPalettes(PALETTES_ALL, 0, 0);
                crate::gl!(gPlttBufferFaded[0] = 0);
            }
            SetGpuReg(
                REG_OFFSET_WIN0H,
                (crate::gl!(task.data[tWinLeft]) as u16) << 8
                    | crate::gl!(task.data[tWinRight]) as u16,
            );
            if crate::gl!(task.data[tWinLeft]) != 0 {
                return;
            }
        }
        3 => {
            crate::gl!(task.data[tWinTop] -= crate::gl!(task.data[tVertIncrement]));
            crate::gl!(task.data[tWinBottom] += crate::gl!(task.data[tVertIncrement]));
            if crate::gl!(task.data[tWinTop]) < 1 || crate::gl!(task.data[tWinBottom]) > 159 {
                crate::gl!(task.data[tWinTop] = 0);
                crate::gl!(task.data[tWinBottom] = DISPLAY_HEIGHT as i16);
                ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
            }
            SetGpuReg(
                REG_OFFSET_WIN0V,
                (crate::gl!(task.data[tWinTop]) as u16) << 8
                    | crate::gl!(task.data[tWinBottom]) as u16,
            );
            if crate::gl!(task.data[tWinTop]) != 0 {
                return;
            }
        }
        _ => {
            SetGpuReg(REG_OFFSET_BLDCNT, crate::gl!(task.data[tBlendCnt]) as u16);
            DestroyTask(taskId);
            return;
        }
    }
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn Task_ComputerScreenCloseEffect(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(gPlttBufferFaded[0] = 0);
        }
        1 => {
            crate::gl!(task.data[tWinLeft] = 0);
            crate::gl!(task.data[tWinRight] = DISPLAY_WIDTH as i16);
            crate::gl!(task.data[tWinTop] = 0);
            crate::gl!(task.data[tWinBottom] = DISPLAY_HEIGHT as i16);
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
            SetGpuReg(
                REG_OFFSET_WIN0H,
                (crate::gl!(task.data[tWinLeft]) as u16) << 8
                    | crate::gl!(task.data[tWinRight]) as u16,
            );
            SetGpuReg(
                REG_OFFSET_WIN0V,
                (crate::gl!(task.data[tWinTop]) as u16) << 8
                    | crate::gl!(task.data[tWinBottom]) as u16,
            );
            SetGpuReg(REG_OFFSET_WININ, 63);
            SetGpuReg(REG_OFFSET_WINOUT, 0);
        }
        2 => {
            crate::gl!(task.data[tWinTop] += crate::gl!(task.data[tVertIncrement]));
            crate::gl!(task.data[tWinBottom] -= crate::gl!(task.data[tVertIncrement]));
            if crate::gl!(task.data[tWinTop]) >= 80 || crate::gl!(task.data[tWinBottom]) <= 81 {
                crate::gl!(task.data[tWinTop] = 80);
                crate::gl!(task.data[tWinBottom] = 81);
                SetGpuReg(REG_OFFSET_BLDCNT, 191);
                SetGpuReg(REG_OFFSET_BLDY, 16);
            }
            SetGpuReg(
                REG_OFFSET_WIN0V,
                (crate::gl!(task.data[tWinTop]) as u16) << 8
                    | crate::gl!(task.data[tWinBottom]) as u16,
            );
            if crate::gl!(task.data[tWinTop]) != 80 {
                return;
            }
        }
        3 => {
            crate::gl!(task.data[tWinLeft] += crate::gl!(task.data[tHorzIncrement]));
            crate::gl!(task.data[tWinRight] -= crate::gl!(task.data[tHorzIncrement]));
            if crate::gl!(task.data[tWinLeft]) >= 120 || crate::gl!(task.data[tWinRight]) <= 120 {
                crate::gl!(task.data[tWinLeft] = 120);
                crate::gl!(task.data[tWinRight] = 120);
                BlendPalettes(PALETTES_ALL, 16, 0);
                crate::gl!(gPlttBufferFaded[0] = 0);
            }
            SetGpuReg(
                REG_OFFSET_WIN0H,
                (crate::gl!(task.data[tWinLeft]) as u16) << 8
                    | crate::gl!(task.data[tWinRight]) as u16,
            );
            if crate::gl!(task.data[tWinLeft]) != 120 {
                return;
            }
        }
        _ => {
            ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            DestroyTask(taskId);
            return;
        }
    }
    crate::gl!(task.data[0] += 1);
}
fn SetCurrentSecretBase() {
    SetCurSecretBaseIdFromPosition(
        crate::gl!(&gPlayerFacingPosition),
        crate::gl!(gMapHeader.events).r(),
    );
    TrySetCurSecretBaseIndex();
}
fn AdjustSecretPowerSpritePixelOffsets() {
    if crate::gl!(gPlayerAvatar.flags) as i32 & 6 != 0 {
        match crate::gl!(gFieldEffectArguments[1]) {
            1 => {
                crate::gl!(gFieldEffectArguments[5] = 16);
                crate::gl!(gFieldEffectArguments[6] = 40);
            }
            2 => {
                crate::gl!(gFieldEffectArguments[5] = 16);
                crate::gl!(gFieldEffectArguments[6] = 8);
            }
            3 => {
                crate::gl!(gFieldEffectArguments[5] = -8);
                crate::gl!(gFieldEffectArguments[6] = 24);
            }
            4 => {
                crate::gl!(gFieldEffectArguments[5] = 24);
                crate::gl!(gFieldEffectArguments[6] = 24);
            }
            _ => {}
        }
    } else {
        match crate::gl!(gFieldEffectArguments[1]) {
            1 => {
                crate::gl!(gFieldEffectArguments[5] = 8);
                crate::gl!(gFieldEffectArguments[6] = 40);
            }
            2 => {
                crate::gl!(gFieldEffectArguments[5] = 8);
                crate::gl!(gFieldEffectArguments[6] = 8);
            }
            3 => {
                crate::gl!(gFieldEffectArguments[5] = -8);
                crate::gl!(gFieldEffectArguments[6] = 24);
            }
            4 => {
                crate::gl!(gFieldEffectArguments[5] = 24);
                crate::gl!(gFieldEffectArguments[6] = 24);
            }
            _ => {}
        }
    }
}
pub fn SetUpFieldMove_SecretPower() -> u8 {
    CheckPlayerHasSecretBase();
    if gSpecialVar_Result.get() == 1 || GetPlayerFacingDirection() != DIR_NORTH {
        return FALSE;
    }
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::to(crate::gl!(&gPlayerFacingPosition.x)),
        crate::global::Loan::to(crate::gl!(&gPlayerFacingPosition.y)),
    );
    let mb: u8 = MapGridGetMetatileBehaviorAt(
        crate::gl!(gPlayerFacingPosition.x) as i32,
        crate::gl!(gPlayerFacingPosition.y) as i32,
    ) as u8;
    if MetatileBehavior_IsSecretBaseCave(mb) == TRUE {
        SetCurrentSecretBase();
        crate::gl!(gFieldCallback2 = Some(FieldCallback_PrepareFadeInFromMenu));
        crate::gl!(gPostMenuFieldCallback = Some(FieldCallback_SecretBaseCave));
        return TRUE;
    }
    if MetatileBehavior_IsSecretBaseTree(mb) == TRUE {
        SetCurrentSecretBase();
        crate::gl!(gFieldCallback2 = Some(FieldCallback_PrepareFadeInFromMenu));
        crate::gl!(gPostMenuFieldCallback = Some(FieldCallback_SecretBaseTree));
        return TRUE;
    }
    if MetatileBehavior_IsSecretBaseShrub(mb) == TRUE {
        SetCurrentSecretBase();
        crate::gl!(gFieldCallback2 = Some(FieldCallback_PrepareFadeInFromMenu));
        crate::gl!(gPostMenuFieldCallback = Some(FieldCallback_SecretBaseShrub));
        return TRUE;
    }
    FALSE
}
pub(crate) fn FieldCallback_SecretBaseCave() {
    crate::gl!(gFieldEffectArguments[0] = GetCursorSelectionMonId() as i32);
    ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_CaveUseSecretPower).link());
}
#[unsafe(no_mangle)]
pub fn FldEff_UseSecretPowerCave() -> u8 {
    let taskId: u8 = CreateFieldMoveTask();
    task_set(
        taskId,
        8,
        (StartSecretBaseCaveFieldEffect as *const () as usize as u32 >> 16) as i16,
    );
    task_set(
        taskId,
        9,
        StartSecretBaseCaveFieldEffect as *const () as usize as u32 as i16,
    );
    crate::fldeff_rocksmash::FIELD_MOVE_FUNCS.set(taskId, Some(StartSecretBaseCaveFieldEffect));
    FALSE
}
pub(crate) fn StartSecretBaseCaveFieldEffect() {
    FieldEffectActiveListRemove(FLDEFF_USE_SECRET_POWER_CAVE);
    FieldEffectStart(FLDEFF_SECRET_POWER_CAVE);
}
#[unsafe(no_mangle)]
pub fn FldEff_SecretPowerCave() -> u8 {
    AdjustSecretPowerSpritePixelOffsets();
    CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_SecretPowerCave),
        crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.x()) as i16
            + crate::gl!(gFieldEffectArguments[5]) as i16,
        crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.y()) as i16
            + crate::gl!(gFieldEffectArguments[6]) as i16,
        148,
    );
    FALSE
}
pub(crate) fn SpriteCB_CaveEntranceInit(sprite: &crate::global::Global<Sprite>) {
    PlaySE(SE_M_ROCK_THROW);
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.callback = Some(SpriteCB_CaveEntranceOpen));
}
pub(crate) fn SpriteCB_CaveEntranceOpen(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) < 40 {
        if ({
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[0])
        }) == 20
        {
            ToggleSecretBaseEntranceMetatile();
        }
    } else {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_CaveEntranceEnd));
    }
}
pub(crate) fn SpriteCB_CaveEntranceEnd(sprite: &crate::global::Global<Sprite>) {
    FieldEffectStop(sprite, FLDEFF_SECRET_POWER_CAVE);
    ScriptContext_Enable();
}
pub(crate) fn FieldCallback_SecretBaseTree() {
    crate::gl!(gFieldEffectArguments[0] = GetCursorSelectionMonId() as i32);
    ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_TreeUseSecretPower).link());
}
#[unsafe(no_mangle)]
pub fn FldEff_UseSecretPowerTree() -> u8 {
    let taskId: u8 = CreateFieldMoveTask();
    task_set(
        taskId,
        8,
        (StartSecretBaseTreeFieldEffect as *const () as usize as u32 >> 16) as i16,
    );
    task_set(
        taskId,
        9,
        StartSecretBaseTreeFieldEffect as *const () as usize as u32 as i16,
    );
    crate::fldeff_rocksmash::FIELD_MOVE_FUNCS.set(taskId, Some(StartSecretBaseTreeFieldEffect));
    FALSE
}
pub(crate) fn StartSecretBaseTreeFieldEffect() {
    FieldEffectActiveListRemove(FLDEFF_USE_SECRET_POWER_TREE);
    FieldEffectStart(FLDEFF_SECRET_POWER_TREE);
}
#[unsafe(no_mangle)]
pub fn FldEff_SecretPowerTree() -> u8 {
    let mb: i16 = MapGridGetMetatileBehaviorAt(
        crate::gl!(gPlayerFacingPosition.x) as i32,
        crate::gl!(gPlayerFacingPosition.y) as i32,
    ) as i16
        & 0xFFF;
    if mb == MB_SECRET_BASE_SPOT_TREE_LEFT {
        crate::gl!(gFieldEffectArguments[7] = 0);
    }
    if mb == MB_SECRET_BASE_SPOT_TREE_RIGHT {
        crate::gl!(gFieldEffectArguments[7] = 2);
    }
    AdjustSecretPowerSpritePixelOffsets();
    CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_SecretPowerTree),
        crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.x()) as i16
            + crate::gl!(gFieldEffectArguments[5]) as i16,
        crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.y()) as i16
            + crate::gl!(gFieldEffectArguments[6]) as i16,
        148,
    );
    if crate::gl!(gFieldEffectArguments[7]) == 1 || crate::gl!(gFieldEffectArguments[7]) == 3 {
        ToggleSecretBaseEntranceMetatile();
    }
    FALSE
}
pub(crate) fn SpriteCB_TreeEntranceInit(sprite: &crate::global::Global<Sprite>) {
    PlaySE(SE_M_SCRATCH);
    crate::gl!(sprite.animNum = crate::gl!(gFieldEffectArguments[7]) as u8);
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.callback = Some(SpriteCB_TreeEntranceOpen));
}
pub(crate) fn SpriteCB_TreeEntranceOpen(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[0]) >= 40 {
        if crate::gl!(gFieldEffectArguments[7]) == 0 || crate::gl!(gFieldEffectArguments[7]) == 2 {
            ToggleSecretBaseEntranceMetatile();
        }
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_TreeEntranceEnd));
    }
}
pub(crate) fn SpriteCB_TreeEntranceEnd(sprite: &crate::global::Global<Sprite>) {
    FieldEffectStop(sprite, FLDEFF_SECRET_POWER_TREE);
    ScriptContext_Enable();
}
pub(crate) fn FieldCallback_SecretBaseShrub() {
    crate::gl!(gFieldEffectArguments[0] = GetCursorSelectionMonId() as i32);
    ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_ShrubUseSecretPower).link());
}
#[unsafe(no_mangle)]
pub fn FldEff_UseSecretPowerShrub() -> u8 {
    let taskId: u8 = CreateFieldMoveTask();
    task_set(
        taskId,
        8,
        (StartSecretBaseShrubFieldEffect as *const () as usize as u32 >> 16) as i16,
    );
    task_set(
        taskId,
        9,
        StartSecretBaseShrubFieldEffect as *const () as usize as u32 as i16,
    );
    crate::fldeff_rocksmash::FIELD_MOVE_FUNCS.set(taskId, Some(StartSecretBaseShrubFieldEffect));
    FALSE
}
pub(crate) fn StartSecretBaseShrubFieldEffect() {
    FieldEffectActiveListRemove(FLDEFF_USE_SECRET_POWER_SHRUB);
    FieldEffectStart(FLDEFF_SECRET_POWER_SHRUB);
}
#[unsafe(no_mangle)]
pub fn FldEff_SecretPowerShrub() -> u8 {
    AdjustSecretPowerSpritePixelOffsets();
    CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_SecretPowerShrub),
        crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.x()) as i16
            + crate::gl!(gFieldEffectArguments[5]) as i16,
        crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.y()) as i16
            + crate::gl!(gFieldEffectArguments[6]) as i16,
        148,
    );
    FALSE
}
pub(crate) fn SpriteCB_ShrubEntranceInit(sprite: &crate::global::Global<Sprite>) {
    PlaySE(SE_M_POISON_POWDER);
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.callback = Some(SpriteCB_ShrubEntranceOpen));
}
pub(crate) fn SpriteCB_ShrubEntranceOpen(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) < 40 {
        crate::gl!(sprite.data[0] += 1);
        if crate::gl!(sprite.data[0]) == 20 {
            ToggleSecretBaseEntranceMetatile();
        }
    } else {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_ShrubEntranceEnd));
    }
}
pub(crate) fn SpriteCB_ShrubEntranceEnd(sprite: &crate::global::Global<Sprite>) {
    FieldEffectStop(sprite, FLDEFF_SECRET_POWER_SHRUB);
    ScriptContext_Enable();
}
#[unsafe(no_mangle)]
pub fn FldEff_SecretBasePCTurnOn() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let taskId: u8 = CreateTask(Some(Task_SecretBasePCTurnOn), 0);
    task_set(taskId, tX, x);
    task_set(taskId, tY, y);
    task_set(taskId, 2, 0);
    FALSE
}
pub(crate) fn Task_SecretBasePCTurnOn(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data.at(2) {
        4 | 12 => {
            MapGridSetMetatileIdAt(*data as i32, *data.at(1) as i32, METATILE_SecretBase_PC_On);
            CurrentMapDrawMetatileAt(*data as i32, *data.at(1) as i32);
        }
        8 | 16 => {
            MapGridSetMetatileIdAt(*data as i32, *data.at(1) as i32, METATILE_SecretBase_PC);
            CurrentMapDrawMetatileAt(*data as i32, *data.at(1) as i32);
        }
        20 => {
            MapGridSetMetatileIdAt(*data as i32, *data.at(1) as i32, METATILE_SecretBase_PC_On);
            CurrentMapDrawMetatileAt(*data as i32, *data.at(1) as i32);
            FieldEffectActiveListRemove(FLDEFF_PCTURN_ON);
            ScriptContext_Enable();
            DestroyTask(taskId);
            return;
        }
        _ => {}
    }
    *data.at(2) += 1;
}
#[unsafe(no_mangle)]
pub fn DoSecretBasePCTurnOffEffect() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    PlaySE(SE_PC_OFF);
    if VarGet(VAR_CURRENT_SECRET_BASE) == 0 {
        MapGridSetMetatileIdAt(x as i32, y as i32, 3616);
    } else {
        MapGridSetMetatileIdAt(x as i32, y as i32, 3617);
    }
    CurrentMapDrawMetatileAt(x as i32, y as i32);
}
pub fn PopSecretBaseBalloon(metatileId: i16, x: i16, y: i16) {
    let taskId: u8 = CreateTask(Some(Task_PopSecretBaseBalloon), 0);
    task_set(taskId, 0, metatileId);
    task_set(taskId, 1, x);
    task_set(taskId, 2, y);
    task_set(taskId, 3, 0);
    task_set(taskId, 4, 1);
}
pub(crate) fn Task_PopSecretBaseBalloon(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(3) == 6 {
        *data.at(3) = 0;
    } else {
        *data.at(3) += 1;
    }
    if *data.at(3) == 0 {
        if *data.at(4) == 2 {
            DoBalloonSoundEffect(*data);
        }
        MapGridSetMetatileIdAt(
            *data.at(1) as i32,
            *data.at(2) as i32,
            *data as u16 + *data.at(4) as u16,
        );
        CurrentMapDrawMetatileAt(*data.at(1) as i32, *data.at(2) as i32);
        if *data.at(4) == 3 {
            DestroyTask(taskId);
        } else {
            *data.at(4) += 1;
        }
    }
}
fn DoBalloonSoundEffect(metatileId: i16) {
    match metatileId {
        METATILE_SecretBase_RedBalloon => {
            PlaySE(SE_BALLOON_RED);
        }
        METATILE_SecretBase_BlueBalloon => {
            PlaySE(SE_BALLOON_BLUE);
        }
        METATILE_SecretBase_YellowBalloon => {
            PlaySE(SE_BALLOON_YELLOW);
        }
        METATILE_SecretBase_MudBall => {
            PlaySE(SE_MUD_BALL);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_Nop47() -> u8 {
    FALSE
}
#[unsafe(no_mangle)]
pub fn FldEff_Nop48() -> u8 {
    FALSE
}
fn DoSecretBaseBreakableDoorEffect(x: i16, y: i16) {
    PlaySE(SE_BREAKABLE_DOOR);
    MapGridSetMetatileIdAt(
        x as i32,
        y as i32,
        METATILE_SecretBase_BreakableDoor_BottomOpen,
    );
    MapGridSetMetatileIdAt(
        x as i32,
        y as i32 - 1,
        METATILE_SecretBase_BreakableDoor_TopOpen,
    );
    CurrentMapDrawMetatileAt(x as i32, y as i32);
    CurrentMapDrawMetatileAt(x as i32, y as i32 - 1);
}
pub(crate) fn Task_ShatterSecretBaseBreakableDoor(taskId: u8) {
    if task_get(taskId, 0) == 7 {
        DoSecretBaseBreakableDoorEffect(task_get(taskId, 1), task_get(taskId, 2));
        DestroyTask(taskId);
    } else {
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    }
}
pub fn ShatterSecretBaseBreakableDoor(x: i16, y: i16) {
    let dir: u8 = GetPlayerFacingDirection();
    if dir == DIR_SOUTH {
        DoSecretBaseBreakableDoorEffect(x, y);
    } else if dir == DIR_NORTH {
        let taskId: u8 = CreateTask(Some(Task_ShatterSecretBaseBreakableDoor), 5);
        task_set(taskId, 0, 0);
        task_set(taskId, 1, x);
        task_set(taskId, 2, y);
    }
}
pub(crate) fn Task_SecretBaseMusicNoteMatSound(taskId: u8) {
    if task_get(taskId, 1) == 7 {
        match task_get(taskId, tMetatileID) {
            METATILE_SecretBase_NoteMat_C_Low => {
                PlaySE(SE_NOTE_C);
            }
            METATILE_SecretBase_NoteMat_D => {
                PlaySE(SE_NOTE_D);
            }
            METATILE_SecretBase_NoteMat_E => {
                PlaySE(SE_NOTE_E);
            }
            METATILE_SecretBase_NoteMat_F => {
                PlaySE(SE_NOTE_F);
            }
            METATILE_SecretBase_NoteMat_G => {
                PlaySE(SE_NOTE_G);
            }
            METATILE_SecretBase_NoteMat_A => {
                PlaySE(SE_NOTE_A);
            }
            METATILE_SecretBase_NoteMat_B => {
                PlaySE(SE_NOTE_B);
            }
            METATILE_SecretBase_NoteMat_C_High => {
                PlaySE(SE_NOTE_C_HIGH);
            }
            _ => {}
        }
        DestroyTask(taskId);
    } else {
        task_set(taskId, 1, task_get(taskId, 1) + 1);
    }
}
pub fn PlaySecretBaseMusicNoteMatSound(metatileId: i16) {
    let taskId: u8 = CreateTask(Some(Task_SecretBaseMusicNoteMatSound), 5);
    task_set(taskId, tMetatileID, metatileId);
    task_set(taskId, 1, 0);
}
pub(crate) fn SpriteCB_GlitterMatSparkle(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[0]) == 8 {
        PlaySE(SE_M_HEAL_BELL);
    }
    if crate::gl!(sprite.data[0]) >= 32 {
        DestroySprite(sprite);
    }
}
pub fn DoSecretBaseGlitterMatSparkle() {
    let mut x: i16 = crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .x
    );
    let mut y: i16 = crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .y
    );
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
        8,
        4,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[22].rom(),
        x,
        y,
        0,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(gSprites[spriteId].oam.set_priority(1));
        crate::gl!(gSprites[spriteId].oam.set_paletteNum(5));
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_GlitterMatSparkle));
        crate::gl!(gSprites[spriteId].data[0] = 0);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_SandPillar() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    LockPlayerFieldControls();
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    crate::gl!(gFieldEffectArguments[5] = x as i32);
    crate::gl!(gFieldEffectArguments[6] = y as i32);
    match GetPlayerFacingDirection() {
        DIR_SOUTH => {
            CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_SandPillar),
                crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.x()) as i16 + 8,
                crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.y()) as i16 + 32,
                0,
            );
        }
        DIR_NORTH => {
            CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_SandPillar),
                crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.x()) as i16 + 8,
                crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.y()) as i16,
                148,
            );
        }
        DIR_WEST => {
            CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_SandPillar),
                crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.x()) as i16 - 8,
                crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.y()) as i16 + 16,
                148,
            );
        }
        DIR_EAST => {
            CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_SandPillar),
                crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.x()) as i16 + 24,
                crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].oam.y()) as i16 + 16,
                148,
            );
        }
        _ => {}
    }
    FALSE
}
pub(crate) fn SpriteCB_SandPillar_BreakTop(sprite: &crate::global::Global<Sprite>) {
    PlaySE(SE_M_ROCK_THROW);
    if MapGridGetMetatileIdAt(
        crate::gl!(gFieldEffectArguments[5]),
        crate::gl!(gFieldEffectArguments[6]) - 1,
    ) == METATILE_SecretBase_SandOrnament_TopWall
    {
        MapGridSetMetatileIdAt(
            crate::gl!(gFieldEffectArguments[5]),
            crate::gl!(gFieldEffectArguments[6]) - 1,
            3586,
        );
    } else {
        MapGridSetMetatileIdAt(
            crate::gl!(gFieldEffectArguments[5]),
            crate::gl!(gFieldEffectArguments[6]) - 1,
            METATILE_SecretBase_SandOrnament_BrokenTop,
        );
    }
    MapGridSetMetatileIdAt(
        crate::gl!(gFieldEffectArguments[5]),
        crate::gl!(gFieldEffectArguments[6]),
        METATILE_SecretBase_Ground,
    );
    CurrentMapDrawMetatileAt(
        crate::gl!(gFieldEffectArguments[5]),
        crate::gl!(gFieldEffectArguments[6]) - 1,
    );
    CurrentMapDrawMetatileAt(
        crate::gl!(gFieldEffectArguments[5]),
        crate::gl!(gFieldEffectArguments[6]),
    );
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.callback = Some(SpriteCB_SandPillar_BreakBase));
}
pub(crate) fn SpriteCB_SandPillar_BreakBase(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) < 18 {
        crate::gl!(sprite.data[0] += 1);
    } else {
        MapGridSetMetatileIdAt(
            crate::gl!(gFieldEffectArguments[5]),
            crate::gl!(gFieldEffectArguments[6]),
            3724,
        );
        CurrentMapDrawMetatileAt(
            crate::gl!(gFieldEffectArguments[5]),
            crate::gl!(gFieldEffectArguments[6]),
        );
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_SandPillar_End));
    }
}
pub(crate) fn SpriteCB_SandPillar_End(sprite: &crate::global::Global<Sprite>) {
    FieldEffectStop(sprite, FLDEFF_SAND_PILLAR);
    ScriptContext_Enable();
}
#[unsafe(no_mangle)]
pub fn InteractWithShieldOrTVDecoration() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let metatileId: i32 = MapGridGetMetatileIdAt(x as i32, y as i32);
    match metatileId {
        METATILE_SecretBase_GoldShield_Base1 => {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                100,
                STR_CONV_MODE_LEFT_ALIGN,
                3,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::table(&crate::data::strings::gText_Gold),
            );
            gSpecialVar_Result.set(0);
            if VarGet(VAR_CURRENT_SECRET_BASE) == 0 {
                return;
            }
            VarSet(
                VAR_SECRET_BASE_LOW_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_GOLD_SHIELD,
            );
        }
        METATILE_SecretBase_SilverShield_Base1 => {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                50,
                STR_CONV_MODE_LEFT_ALIGN,
                2,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::table(&crate::data::strings::gText_Silver),
            );
            gSpecialVar_Result.set(0);
            if VarGet(VAR_CURRENT_SECRET_BASE) == 0 {
                return;
            }
            VarSet(
                VAR_SECRET_BASE_LOW_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_SILVER_SHIELD,
            );
        }
        METATILE_SecretBase_TV => {
            gSpecialVar_Result.set(1);
            if VarGet(VAR_CURRENT_SECRET_BASE) == 0 {
                return;
            }
            VarSet(
                VAR_SECRET_BASE_LOW_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_TV,
            );
        }
        METATILE_SecretBase_RoundTV => {
            gSpecialVar_Result.set(2);
            if VarGet(VAR_CURRENT_SECRET_BASE) == 0 {
                return;
            }
            VarSet(
                VAR_SECRET_BASE_LOW_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_TV,
            );
        }
        METATILE_SecretBase_CuteTV => {
            gSpecialVar_Result.set(3);
            if VarGet(VAR_CURRENT_SECRET_BASE) == 0 {
                return;
            }
            VarSet(
                VAR_SECRET_BASE_LOW_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_TV,
            );
        }
        _ => {}
    }
}
pub fn IsLargeBreakableDecoration(metatileId: u16, checkBase: u8) -> u8 {
    if CurMapIsSecretBase() == 0 {
        return FALSE;
    }
    if checkBase == 0 {
        if metatileId == METATILE_SecretBase_SandOrnament_Top
            || metatileId == METATILE_SecretBase_SandOrnament_TopWall as u16
        {
            return TRUE;
        }
        if metatileId == METATILE_SecretBase_BreakableDoor_TopClosed {
            return TRUE;
        }
    } else {
        if metatileId == METATILE_SecretBase_SandOrnament_Base1 {
            return TRUE;
        }
        if metatileId == METATILE_SecretBase_BreakableDoor_BottomClosed {
            return TRUE;
        }
    }
    FALSE
}
pub(crate) fn Task_FieldPoisonEffect(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            *data.at(1) += 2;
            if *data.at(1) > 8 {
                *data += 1;
            }
        }
        1 => {
            *data.at(1) -= 2;
            if *data.at(1) == 0 {
                *data += 1;
            }
        }
        2 => {
            DestroyTask(taskId);
            return;
        }
        _ => {}
    }
    SetGpuReg(
        REG_OFFSET_MOSAIC,
        (*data.at(1) as u16) << 4 | *data.at(1) as u16,
    );
}
#[unsafe(no_mangle)]
pub fn FldEffPoison_Start() {
    PlaySE(SE_FIELD_POISON);
    CreateTask(Some(Task_FieldPoisonEffect), 80);
}
pub fn FldEffPoison_IsActive() -> u32 {
    FuncIsActiveTask(Some(Task_FieldPoisonEffect)) as u32
}
pub(crate) fn Task_WateringBerryTreeAnim(taskId: u8) {
    task_set_func(taskId, Some(Task_WateringBerryTreeAnim_Start));
}
pub(crate) fn Task_WateringBerryTreeAnim_Start(taskId: u8) {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(playerObjEvent) == 0
        || ObjectEventClearHeldMovementIfFinished(playerObjEvent) != 0
    {
        SetPlayerAvatarWatering(GetPlayerFacingDirection());
        ObjectEventSetHeldMovement(
            playerObjEvent,
            GetWalkInPlaceNormalMovementAction(GetPlayerFacingDirection() as u32),
        );
        task_set_func(taskId, Some(Task_WateringBerryTreeAnim_Continue));
    }
}
pub(crate) fn Task_WateringBerryTreeAnim_Continue(taskId: u8) {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventClearHeldMovementIfFinished(playerObjEvent) != 0 {
        let value: i16 = {
            let t1 = task_get(taskId, 1);
            task_set(taskId, 1, task_get(taskId, 1) + 1);
            t1
        };
        if value < 10 {
            ObjectEventSetHeldMovement(
                playerObjEvent,
                GetWalkInPlaceNormalMovementAction(GetPlayerFacingDirection() as u32),
            );
        } else {
            task_set_func(taskId, Some(Task_WateringBerryTreeAnim_End));
        }
    }
}
pub(crate) fn Task_WateringBerryTreeAnim_End(taskId: u8) {
    SetPlayerAvatarTransitionFlags(GetPlayerAvatarFlags() as u16);
    DestroyTask(taskId);
    ScriptContext_Enable();
}
#[unsafe(no_mangle)]
pub fn DoWateringBerryTreeAnim() {
    CreateTask(Some(Task_WateringBerryTreeAnim), 80);
}
pub fn CreateRecordMixingLights() -> u8 {
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_RecordMixLights).link());
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_RecordMixLights),
        0,
        0,
        82,
    );
    if spriteId == MAX_SPRITES {
        return MAX_SPRITES;
    } else {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        GetMapCoordsFromSpritePos(
            16,
            13,
            crate::global::Loan::to(crate::gl!(&sprite.x)),
            crate::global::Loan::to(crate::gl!(&sprite.y)),
        );
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.x += 16);
        crate::gl!(sprite.y += 2);
    }
    spriteId
}
pub fn DestroyRecordMixingLights() {
    for i in 0..(MAX_SPRITES as i32) {
        if crate::gl!(gSprites[i].template)
            == crate::global::Rom::of(&*sSpriteTemplate_RecordMixLights)
        {
            FreeSpritePalette(crate::gl!(&gSprites[i]));
            DestroySprite(crate::gl!(&gSprites[i]));
        }
    }
}
