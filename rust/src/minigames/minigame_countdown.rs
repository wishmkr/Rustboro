//! Translated from `src/minigame_countdown.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::link::gRecvCmds;
use crate::link::{GetMultiplayerId, gReceivedRemoteLinkPlayers};
use crate::link_rfu_2::Rfu_SendPacket;
use crate::sound::PlaySE;
#[allow(unused_imports)]
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SetSpriteMatrixAnchor;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::task::task_set;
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
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const sState: usize = 0;
const tState: usize = 0;
const sInterval: usize = 1;
const tFuncSetId: usize = 1;
const tTilesTag: usize = 2;
const sTaskId: usize = 3;
const tPalTag: usize = 3;
// Data tables (translate with cdata.py): s321Start_Static_Pal s321Start_Static_Gfx sSpriteSheet_321Start_Static sSpritePalette_321Start_Static sAnim_StaticCountdown_Three sAnim_StaticCountdown_Two sAnim_StaticCountdown_One sAnim_StaticCountdown_StartLeft sAnim_StaticCountdown_StartMid sAnim_StaticCountdown_StartRight sAnims_StaticCountdown sSpriteTemplate_StaticCountdown sStaticCountdownFuncs s321Start_Pal s321Start_Gfx sOamData_Numbers sOamData_Start sAnim_Numbers_Three sAnim_Numbers_Two sAnim_Numbers_One sAnimTable_Numbers sAnim_StartLeft sAnim_StartRight sAnimTable_Start sAffineAnim_Numbers_Normal sAffineAnim_Numbers_Squash sAffineAnim_Numbers_Stretch sAffineAnim_Numbers_Land sAffineAnimTable_Numbers

const ANIM_ONE: i16 = 2;
const ANIM_START_LEFT: i16 = 3;
const ANIM_START_MID: u8 = 4;
const ANIM_START_RIGHT: u8 = 5;
const ANIM_THREE: i16 = 0;
const ANIM_TWO: i16 = 1;
const FUNC_FREE: i32 = 1;
const FUNC_INIT: i32 = 0;
const FUNC_RUN: i32 = 3;
const FUNC_START: i32 = 2;
const STATE_END: i16 = 4;
const STATE_IDLE: i16 = 1;
const STATE_RUN: i16 = 3;
const STATE_START: i16 = 2;

static s321Start_Gfx: Table<CArray<u32, 277>> =
    Table((&raw const crate::data::minigame_countdown::s321Start_Gfx).cast());
static s321Start_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::minigame_countdown::s321Start_Pal).cast());
static sAffineAnimTable_Numbers: Table<CArray<crate::global::Rom<AffineAnimCmd>, 4>> =
    Table((&raw const crate::data::minigame_countdown::sAffineAnimTable_Numbers).cast());
static sAnimTable_Numbers: Table<CArray<crate::global::Rom<AnimCmd>, 3>> =
    Table((&raw const crate::data::minigame_countdown::sAnimTable_Numbers).cast());
static sAnimTable_Start: Table<CArray<crate::global::Rom<AnimCmd>, 2>> =
    Table((&raw const crate::data::minigame_countdown::sAnimTable_Start).cast());
static sOamData_Numbers: Table<OamData> =
    Table((&raw const crate::data::minigame_countdown::sOamData_Numbers).cast());
static sOamData_Start: Table<OamData> =
    Table((&raw const crate::data::minigame_countdown::sOamData_Start).cast());
static sSpritePalette_321Start_Static: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::minigame_countdown::sSpritePalette_321Start_Static).cast());
static sSpriteSheet_321Start_Static: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::minigame_countdown::sSpriteSheet_321Start_Static).cast());
static sSpriteTemplate_StaticCountdown: Table<CArray<SpriteTemplate, 1>> =
    Table((&raw const crate::data::minigame_countdown::sSpriteTemplate_StaticCountdown).cast());
static sStaticCountdownFuncs: Table<CArray<CArray<Option<fn(u8)>, 4>, 1>> =
    Table((&raw const crate::data::minigame_countdown::sStaticCountdownFuncs).cast());

fn CreateStaticCountdownTask(funcSetId: u8, taskPriority: u8) -> u32 {
    let taskId: u8 = CreateTask(Some(Task_StaticCountdown), taskPriority);
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[tState] = STATE_IDLE);
    crate::gl!(task.data[tFuncSetId] = funcSetId as i16);
    sStaticCountdownFuncs[funcSetId][0].unwrap_or_else(|| crate::c::missing())(taskId);
    taskId as u32
}
fn StartStaticCountdown() -> u32 {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_StaticCountdown));
    if taskId == TASK_NONE {
        return FALSE as u32;
    }
    task_set(taskId, tState, STATE_START);
    TRUE as u32
}
fn IsStaticCountdownRunning() -> u32 {
    FuncIsActiveTask(Some(Task_StaticCountdown)) as u32
}
pub(crate) fn Task_StaticCountdown(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        STATE_START => {
            sStaticCountdownFuncs[*data.at(1)][2].unwrap_or_else(|| crate::c::missing())(taskId);
            *data = STATE_RUN;
        }
        STATE_RUN => {
            sStaticCountdownFuncs[*data.at(1)][3].unwrap_or_else(|| crate::c::missing())(taskId);
        }
        STATE_END => {
            sStaticCountdownFuncs[*data.at(1)][1].unwrap_or_else(|| crate::c::missing())(taskId);
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn StaticCountdown_CreateSprites(taskId: u8, data: crate::global::Loan<'_, i16>) {
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&sSpriteSheet_321Start_Static[*data.at(3)])
            .link()
            .r(),
    );
    LoadSpritePalette(crate::global::Rom::of(&sSpritePalette_321Start_Static[*data.at(4)]).link());
    let mut i: u8 = 0;
    while (i as i16) < *data.at(8) {
        *data.at(13 + i as i32) = CreateSprite(
            crate::global::Rom::of(&sSpriteTemplate_StaticCountdown[*data.at(2)]),
            *data.at(9),
            *data.at(10),
            *data.at(7) as u8,
        ) as i16;
        i += 1;
    }
    i = 0;
    while (i as i16) < *data.at(8) {
        sprite = {
            let gl_i0 = *data.at(13 + i as i32);
            crate::gl!(&gSprites[gl_i0])
        };
        crate::gl!(sprite.oam.set_priority(*data.at(6) as u16));
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.data[sInterval] = *data.at(5));
        crate::gl!(sprite.data[3] = taskId as i16);
        crate::gl!(sprite.data[4] = i as i16);
        crate::gl!(sprite.data[5] = *data.at(13));
        i += 1;
    }
}
pub(crate) fn Task_StaticCountdown_Init(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(2) = 0;
    *data.at(3) = 0;
    *data.at(4) = 0;
    *data.at(5) = 60;
    *data.at(6) = 0;
    *data.at(7) = 0;
    *data.at(8) = 3;
    *data.at(9) = 120;
    *data.at(10) = 88;
    StaticCountdown_CreateSprites(taskId, data);
    StartSpriteAnim(
        {
            let gl_i1 = *data.at(14);
            crate::gl!(&gSprites[gl_i1])
        },
        ANIM_START_MID,
    );
    {
        let gl_i2 = *data.at(14);
        crate::gl!(gSprites[gl_i2].x2 = -32)
    };
    StartSpriteAnim(
        {
            let gl_i3 = *data.at(15);
            crate::gl!(&gSprites[gl_i3])
        },
        ANIM_START_RIGHT,
    );
    {
        let gl_i4 = *data.at(15);
        crate::gl!(gSprites[gl_i4].x2 = 32)
    };
}
pub(crate) fn Task_StaticCountdown_Free(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut i: u8 = 0;
    while (i as i16) < *data.at(8) {
        DestroySprite({
            let gl_i5 = *data.at(13 + i as i32);
            crate::gl!(&gSprites[gl_i5])
        });
        i += 1;
    }
    FreeSpriteTilesByTag(sSpriteSheet_321Start_Static[*data.at(3)].tag);
    FreeSpritePaletteByTag(sSpritePalette_321Start_Static[*data.at(4)].tag);
}
pub(crate) fn SpriteCB_StaticCountdown(sprite: &crate::global::Global<Sprite>) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Loan::to(crate::gl!(
        &gTasks[crate::gl!(sprite.data[sTaskId])].data[0]
    ));
    if rem_i32(*data.at(11) as i32, *data.at(5) as i32) != 0 {
        return;
    }
    if *data.at(11) == *data.at(10) {
        return;
    }
    *data.at(10) = *data.at(11);
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[2]);
        let mut fall = false;
        if sw1 == ANIM_THREE {
            fall = true;
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if fall || sw1 == ANIM_TWO || sw1 == ANIM_ONE {
            PlaySE(SE_BALL_BOUNCE_1);
            StartSpriteAnim(sprite, crate::gl!(sprite.data[2]) as u8);
            break 'l1;
        }
        if sw1 == ANIM_START_LEFT {
            PlaySE(SE_PIN);
            StartSpriteAnim(sprite, crate::gl!(sprite.data[2]) as u8);
            crate::gl!(gSprites[*data.at(14)].set_invisible(FALSE as u16));
            crate::gl!(gSprites[*data.at(15)].set_invisible(FALSE as u16));
            break 'l1;
        }
        if sw1 == 4 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(gSprites[*data.at(14)].set_invisible(1));
            crate::gl!(gSprites[*data.at(15)].set_invisible(TRUE as u16));
            *data = STATE_END;
            return;
        }
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Task_StaticCountdown_Start(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    PlaySE(SE_BALL_BOUNCE_1);
    {
        let gl_i6 = *data.at(13);
        crate::gl!(gSprites[gl_i6].callback = Some(SpriteCB_StaticCountdown))
    };
    crate::gl!(gSprites[*data.at(13)].set_invisible(0));
    task_set(taskId, tState, STATE_RUN);
}
pub(crate) fn Task_StaticCountdown_Run(taskId: u8) {
    let mut packet: CArray<u16, 6> = zeroed();
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if gReceivedRemoteLinkPlayers.get() != 0 {
        if crate::gl!(gRecvCmds[0][1]) == LINKCMD_COUNTDOWN {
            *data.at(11) = crate::gl!(gRecvCmds[0][2]) as i16;
        }
        if GetMultiplayerId() == 0 {
            *data.at(12) += 1;
            crate::c::fill(&mut packet, 0, 12);
            packet[0] = LINKCMD_COUNTDOWN;
            packet[1] = *data.at(12) as u16;
            Rfu_SendPacket(crate::global::Loan::items(&mut packet).cast());
        }
    } else {
        *data.at(11) += 1;
    }
}
pub fn StartMinigameCountdown(tilesTag: u16, palTag: u16, x: i16, y: i16, subpriority: u8) {
    let taskId: u8 = CreateTask(Some(Task_MinigameCountdown), 80);
    task_set(taskId, tTilesTag, tilesTag as i16);
    task_set(taskId, tPalTag, palTag as i16);
    task_set(taskId, 4, x);
    task_set(taskId, 5, y);
    task_set(taskId, 6, subpriority as i16);
}
pub fn IsMinigameCountdownRunning() -> u32 {
    FuncIsActiveTask(Some(Task_MinigameCountdown)) as u32
}
pub(crate) fn Task_MinigameCountdown(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            Load321StartGfx(*data.at(2) as u16, *data.at(3) as u16);
            *data.at(7) = CreateNumberSprite(
                *data.at(2) as u16,
                *data.at(3) as u16,
                *data.at(4),
                *data.at(5),
                *data.at(6) as u8,
            ) as i16;
            CreateStartSprite(
                *data.at(2) as u16,
                *data.at(3) as u16,
                *data.at(4),
                *data.at(5),
                *data.at(6) as u8,
                data.at(8),
                data.at(9),
            );
            *data += 1;
        }
        1 => {
            if RunMinigameCountdownDigitsAnim(*data.at(7) as u8) == 0 {
                InitStartGraphic(*data.at(7) as u8, *data.at(8) as u8, *data.at(9) as u8);
                FreeSpriteOamMatrix({
                    let gl_i7 = *data.at(7);
                    crate::gl!(&gSprites[gl_i7])
                });
                DestroySprite({
                    let gl_i8 = *data.at(7);
                    crate::gl!(&gSprites[gl_i8])
                });
                *data += 1;
            }
        }
        2 if IsStartGraphicAnimRunning(*data.at(8) as u8) == 0 => {
            DestroySprite({
                let gl_i9 = *data.at(8);
                crate::gl!(&gSprites[gl_i9])
            });
            DestroySprite({
                let gl_i10 = *data.at(9);
                crate::gl!(&gSprites[gl_i10])
            });
            FreeSpriteTilesByTag(*data.at(2) as u16);
            FreeSpritePaletteByTag(*data.at(3) as u16);
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn RunMinigameCountdownDigitsAnim(spriteId: u8) -> u32 {
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            SetSpriteMatrixAnchor(sprite, NO_ANCHOR, 26);
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            if crate::gl!(sprite.data[2]) == 0 {
                PlaySE(SE_BALL_BOUNCE_2);
            }
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) >= 20
            {
                crate::gl!(sprite.data[2] = 0);
                StartSpriteAffineAnim(sprite, 1);
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if crate::gl!(sprite.affineAnimEnded()) != 0 {
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) >= 4
            {
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.data[sState] += 1);
                StartSpriteAffineAnim(sprite, 2);
            }
            break 'l1;
        }
        if sw1 == 4 {
            crate::gl!(sprite.y -= 4);
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) >= 8
            {
                if crate::gl!(sprite.data[4]) < 2 {
                    StartSpriteAnim(sprite, crate::gl!(sprite.data[4]) as u8 + 1);
                    crate::gl!(sprite.data[2] = 0);
                    crate::gl!(sprite.data[sState] += 1);
                } else {
                    crate::gl!(sprite.data[sState] = 7);
                    return FALSE as u32;
                }
            }
            break 'l1;
        }
        if sw1 == 5 {
            crate::gl!(sprite.y += 4);
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) >= 8
            {
                crate::gl!(sprite.data[2] = 0);
                StartSpriteAffineAnim(sprite, 3);
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 6 {
            if crate::gl!(sprite.affineAnimEnded()) != 0 {
                crate::gl!(sprite.data[4] += 1);
                crate::gl!(sprite.data[sState] = 1);
            }
            break 'l1;
        }
        if sw1 == 7 {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn InitStartGraphic(spriteId1: u8, spriteId2: u8, spriteId3: u8) {
    crate::gl!(gSprites[spriteId2].y2 = -40);
    crate::gl!(gSprites[spriteId3].y2 = -40);
    crate::gl!(gSprites[spriteId2].set_invisible(FALSE as u16));
    crate::gl!(gSprites[spriteId3].set_invisible(FALSE as u16));
    crate::gl!(gSprites[spriteId2].callback = Some(SpriteCB_Start));
    crate::gl!(gSprites[spriteId3].callback = Some(SpriteCB_Start));
}
fn IsStartGraphicAnimRunning(spriteId: u8) -> u32 {
    (crate::gl!(gSprites[spriteId].callback)
        == Some(SpriteCB_Start as fn(crate::global::Ref<Sprite>))) as u32
}
pub(crate) fn SpriteCB_Start(sprite: &crate::global::Global<Sprite>) {
    let mut y: i32 = 0;
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&sprite.data[0]));
    'l1: {
        let sw1: i16 = *data;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            *data.at(4) = 64;
            *data.at(5) = crate::gl!(sprite.y2) << 4;
            *data += 1;
        }
        if fall || sw1 == 1 {
            *data.at(5) += *data.at(4);
            *data.at(4) += 1;
            crate::gl!(sprite.y2 = *data.at(5) >> 4);
            if crate::gl!(sprite.y2) >= 0 {
                PlaySE(SE_BALL_BOUNCE_2);
                crate::gl!(sprite.y2 = 0);
                *data += 1;
            }
            break 'l1;
        }
        if sw1 == 2 {
            *data.at(1) += 12;
            if *data.at(1) >= 128 {
                PlaySE(SE_BALL_BOUNCE_2);
                *data.at(1) = 0;
                *data += 1;
            }
            y = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[*data.at(1)]
                as i32;
            crate::gl!(sprite.y2 = -((y >> 4) as i16));
            break 'l1;
        }
        if sw1 == 3 {
            *data.at(1) += 16;
            if *data.at(1) >= 128 {
                PlaySE(SE_BALL_BOUNCE_2);
                *data.at(1) = 0;
                *data += 1;
            }
            crate::gl!(
                sprite.y2 = -((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [*data.at(1)]
                    >> 5)
            );
            break 'l1;
        }
        if sw1 == 4 {
            if ({
                *data.at(1) += 1;
                *data.at(1)
            }) > 40
            {
                crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
            }
            break 'l1;
        }
    }
}
fn Load321StartGfx(tileTag: u16, palTag: u16) {
    let mut spriteSheet: CompressedSpriteSheet = zeroed();
    spriteSheet.data = crate::global::Link::first(&*s321Start_Gfx);
    spriteSheet.size = 0xE00;
    spriteSheet.tag = 0;
    let mut spritePalette: SpritePalette = zeroed();
    spritePalette.data = crate::global::Link::first(&*s321Start_Pal);
    spritePalette.tag = 0;
    spriteSheet.tag = tileTag;
    spritePalette.tag = palTag;
    LoadCompressedSpriteSheet(crate::global::lend(&mut spriteSheet));
    LoadSpritePalette(crate::global::Loan::of(&mut spritePalette));
}
fn CreateNumberSprite(tileTag: u16, palTag: u16, x: i16, y: i16, subpriority: u8) -> u8 {
    let mut spriteTemplate: SpriteTemplate = zeroed();
    spriteTemplate.oam = crate::global::Rom::of(&*sOamData_Numbers);
    spriteTemplate.anims = crate::global::Rom::of(&sAnimTable_Numbers[0]);
    spriteTemplate.affineAnims = crate::global::Rom::of(&sAffineAnimTable_Numbers[0]);
    spriteTemplate.callback = Some(SpriteCallbackDummy);
    spriteTemplate.tileTag = tileTag;
    spriteTemplate.paletteTag = palTag;
    CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        x,
        y,
        subpriority,
    )
}
fn CreateStartSprite(
    tileTag: u16,
    palTag: u16,
    x: i16,
    y: i16,
    subpriority: u8,
    mut spriteId1: crate::global::Loan<'_, i16>,
    mut spriteId2: crate::global::Loan<'_, i16>,
) {
    let mut spriteTemplate: SpriteTemplate = zeroed();
    spriteTemplate.oam = crate::global::Rom::of(&*sOamData_Start);
    spriteTemplate.anims = crate::global::Rom::of(&sAnimTable_Start[0]);
    spriteTemplate.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    spriteTemplate.callback = Some(SpriteCallbackDummy);
    spriteTemplate.tileTag = tileTag;
    spriteTemplate.paletteTag = palTag;
    *spriteId1 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        x - 32,
        y,
        subpriority,
    ) as i16;
    *spriteId2 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        x + 32,
        y,
        subpriority,
    ) as i16;
    crate::gl!(gSprites[*spriteId1].set_invisible(TRUE as u16));
    crate::gl!(gSprites[*spriteId2].set_invisible(TRUE as u16));
    StartSpriteAnim(
        {
            let gl_i11 = *spriteId2;
            crate::gl!(&gSprites[gl_i11])
        },
        1,
    );
}
