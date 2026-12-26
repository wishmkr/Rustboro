//! Translated from `src/pokeball.c` by tools/rustport/c2rs.py.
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
    clippy::too_many_arguments,
    dead_code,
    unused_assignments
)]

use crate::agb_main::gMain;
use crate::battle_anim_mons::{
    AnimTranslateLinear, GetBattlerAtPosition, GetBattlerPosition, GetBattlerSide,
    GetBattlerSpriteCoord, InitAnimArcTranslation, IsDoubleBattle, TranslateAnimHorizontalArc,
};
use crate::battle_anim_throw::{AnimateBallOpenParticles, ItemIdToBallId, LaunchBallFadeMonTask};
use crate::battle_gfx_sfx_util::ShouldPlayNormalMonCry;
use crate::battle_main::{
    SpriteCB_OpponentMonFromBall, SpriteCB_PlayerMonFromBall, gActiveBattler,
    gBattleSpritesDataPtr, gBattleTypeFlags, gBattlerTarget, gDoingBattleAnim,
};
use crate::battle_main::{gBattlerPartyIndexes, gBattlerSpriteIds, gHealthboxSpriteIds};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::m4a::{gMPlayInfo_BGM, m4aMPlayAllStop, m4aMPlayStop, m4aMPlayVolumeControl};
use crate::pokemon::{DoMonFrontSpriteAnimation, GetMonData2, gEnemyParty, gPlayerParty};
use crate::sound::{
    IsBGMPlaying, IsCryPlayingOrClearCrySongs, PlayCry_ByMode, PlayCry_ReleaseDouble, PlaySE,
    StopCryAndClearCrySongs,
};
use crate::sprite::AnimateSprite;
use crate::sprite::ChangeSpriteAffineAnim;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    FreeOamMatrix, FreeSpritePaletteByTag, FreeSpriteTilesByTag, GetSpriteTileStartByTag,
};
use crate::task::{DestroyTask, TaskDummy};
use crate::task::{task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateInvisibleSpriteWithCallback` with this module's view of its types.
#[inline]
fn CreateInvisibleSpriteWithCallback(a0: Option<fn(crate::global::Ref<Sprite>)>) -> u8 {
    crate::util::CreateInvisibleSpriteWithCallback(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `LZDecompressVram` with this module's view of its types.
#[inline]
fn LZDecompressVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressVram(a0.rom().cast(), a1);
}
/// `LoadCompressedSpritePaletteUsingHeap` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePaletteUsingHeap(a0: &crate::global::Global<CompressedSpritePalette>) -> u8 {
    crate::decompress::LoadCompressedSpritePaletteUsingHeap(crate::global::View::of_cell(a0).cast())
}
/// `LoadCompressedSpriteSheetUsingHeap` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheetUsingHeap(a0: &crate::global::Global<CompressedSpriteSheet>) -> u8 {
    crate::decompress::LoadCompressedSpriteSheetUsingHeap(crate::global::View::of_cell(a0).cast())
}
// The C's names for task and sprite data slots.
const sMonSpriteId: usize = 0;
const sSpeedX: usize = 0;
const tCryTaskSpecies: usize = 0;
const sDelay: usize = 1;
const sDelayTimer: usize = 1;
const sSpeedY: usize = 1;
const tCryTaskPan: usize = 1;
const tPan: usize = 1;
const sMonPalNum: usize = 2;
const tCryTaskWantedCry: usize = 2;
const tThrowId: usize = 2;
const sFadePalsLo: usize = 3;
const tBattler: usize = 3;
const tCryTaskBattler: usize = 3;
const sFadePalsHi: usize = 4;
const tCryTaskMonSpriteId: usize = 4;
const tOpponentBattler: usize = 4;
const sFinalMonX: usize = 5;
const sTimer: usize = 5;
const tCryTaskMonPtr1: usize = 5;
const sBattler: usize = 6;
const sFinalMonY: usize = 6;
const tCryTaskMonPtr2: usize = 6;
const sSpecies: usize = 7;
const sTrigIdx: usize = 7;
const tCryTaskFrames: usize = 10;
const tCryTaskState: usize = 15;
// Data tables (translate with cdata.py): gBallSpriteSheets gBallSpritePalettes sBallOamData sBallAnimSeq3 sBallAnimSeq5 sBallAnimSeq4 sBallAnimSeq6 sBallAnimSeq0 sBallAnimSeq1 sBallAnimSeq2 sBallAnimSequences sAffineAnim_BallRotate_0 sAffineAnim_BallRotate_Right sAffineAnim_BallRotate_Left sAffineAnim_BallRotate_3 sAffineAnim_BallRotate_4 sAffineAnim_BallRotate gBallSpriteTemplates

static gBallSpritePalettes: Table<CArray<CompressedSpritePalette, 12>> =
    Table((&raw const crate::data::pokeball::gBallSpritePalettes).cast());
static gBallSpriteSheets: Table<CArray<CompressedSpriteSheet, 12>> =
    Table((&raw const crate::data::pokeball::gBallSpriteSheets).cast());
static gBallSpriteTemplates: Table<CArray<SpriteTemplate, 12>> =
    Table((&raw const crate::data::pokeball::gBallSpriteTemplates).cast());

pub fn DoPokeballSendOutAnimation(pan: i16, kindOfThrow: u8) -> u8 {
    gDoingBattleAnim.set(TRUE);
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(gActiveBattler.get())
            .r())
        .set_ballAnimActive(TRUE)
    );
    let taskId: u8 = CreateTask(Some(Task_DoPokeballSendOutAnim), 5);
    task_set(taskId, tPan, pan);
    task_set(taskId, tThrowId, kindOfThrow as i16);
    task_set(taskId, tBattler, gActiveBattler.get() as i16);
    0
}
pub(crate) fn Task_DoPokeballSendOutAnim(taskId: u8) {
    let mut itemId: u16 = 0;
    let mut notSendOut: u8 = FALSE;
    if task_get(taskId, 0) == 0 {
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        return;
    }
    let throwCaseId: u16 = task_get(taskId, 2) as u16;
    let battler: u8 = task_get(taskId, tBattler) as u8;
    if GetBattlerSide(battler) != B_SIDE_PLAYER {
        itemId = GetMonData2(
            crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
            MON_DATA_POKEBALL,
        ) as u16;
    } else {
        itemId = GetMonData2(
            crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
            MON_DATA_POKEBALL,
        ) as u16;
    }
    let ballId: u16 = ItemIdToBallId(itemId) as u16;
    LoadBallGfx(ballId as u8);
    let ballSpriteId: u8 = CreateSprite(
        crate::global::Rom::of(&gBallSpriteTemplates[ballId]),
        32,
        80,
        29,
    );
    crate::gl!(gSprites[ballSpriteId].data[0] = 0x80);
    crate::gl!(gSprites[ballSpriteId].data[1] = 0);
    crate::gl!(gSprites[ballSpriteId].data[7] = throwCaseId as i16);
    match throwCaseId {
        255 => {
            gBattlerTarget.set(battler);
            crate::gl!(gSprites[ballSpriteId].x = 24);
            crate::gl!(gSprites[ballSpriteId].y = 68);
            crate::gl!(gSprites[ballSpriteId].callback = Some(SpriteCB_PlayerMonSendOut_1));
        }
        254 => {
            crate::gl!(
                gSprites[ballSpriteId].x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X) as i16
            );
            crate::gl!(
                gSprites[ballSpriteId].y =
                    GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as i16 + 24
            );
            gBattlerTarget.set(battler);
            crate::gl!(gSprites[ballSpriteId].data[0] = 0);
            crate::gl!(gSprites[ballSpriteId].callback = Some(SpriteCB_OpponentMonSendOut));
        }
        _ => {
            gBattlerTarget.set(GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT));
            notSendOut = TRUE;
        }
    }
    {
        let gl_i0 = sBattler;
        crate::gl!(gSprites[ballSpriteId].data[gl_i0] = gBattlerTarget.get() as i16)
    };
    if notSendOut == 0 {
        DestroyTask(taskId);
        return;
    }
    crate::gl!(gSprites[ballSpriteId].data[0] = 34);
    crate::gl!(
        gSprites[ballSpriteId].data[2] =
            GetBattlerSpriteCoord(gBattlerTarget.get(), BATTLER_COORD_X) as i16
    );
    crate::gl!(
        gSprites[ballSpriteId].data[4] =
            GetBattlerSpriteCoord(gBattlerTarget.get(), BATTLER_COORD_Y) as i16 - 16
    );
    crate::gl!(gSprites[ballSpriteId].data[5] = -40);
    InitAnimArcTranslation(crate::gl!(&gSprites[ballSpriteId]));
    crate::gl!(gSprites[ballSpriteId].oam.affineParam = taskId as u16);
    task_set(taskId, 4, gBattlerTarget.get() as i16);
    task_set_func(taskId, Some(TaskDummy));
    PlaySE(SE_BALL_THROW);
}
pub(crate) fn SpriteCB_BallThrow(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        let taskId: u8 = crate::gl!(sprite.oam.affineParam) as u8;
        let opponentBattler: u8 = task_get(taskId, tOpponentBattler) as u8;
        let noOfShakes: u8 = task_get(taskId, tThrowId) as u8;
        StartSpriteAnim(sprite, 1);
        crate::gl!(sprite.set_affineAnimPaused(TRUE));
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[5] = 0);
        let ballId: u16 = ItemIdToBallId(GetBattlerPokeballItemId(opponentBattler)) as u16;
        AnimateBallOpenParticles(
            crate::gl!(sprite.x) as u8,
            crate::gl!(sprite.y) as u8 - 5,
            1,
            28,
            ballId as u8,
        );
        crate::gl!(
            sprite.data[0] = LaunchBallFadeMonTask(0, opponentBattler, 14, ballId as u8) as i16
        );
        crate::gl!(sprite.data[sBattler] = opponentBattler as i16);
        crate::gl!(sprite.data[7] = noOfShakes as i16);
        DestroyTask(taskId);
        crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_ReachMon));
    }
}
pub(crate) fn SpriteCB_BallThrow_ReachMon(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_StartShrinkMon));
}
pub(crate) fn SpriteCB_BallThrow_StartShrinkMon(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[5] += 1);
        crate::gl!(sprite.data[5])
    }) == 10
    {
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_ShrinkMon));
        StartSpriteAffineAnim(
            crate::gl!(
                &gSprites[{
                    let gl_i1 = crate::gl!(sprite.data[sBattler]);
                    crate::gl!(gBattlerSpriteIds[gl_i1])
                }]
            ),
            BATTLER_AFFINE_RETURN,
        );
        AnimateSprite(crate::gl!(
            &gSprites[{
                let gl_i2 = crate::gl!(sprite.data[sBattler]);
                crate::gl!(gBattlerSpriteIds[gl_i2])
            }]
        ));
        crate::gl!(
            gSprites[{
                let gl_i3 = crate::gl!(sprite.data[sBattler]);
                crate::gl!(gBattlerSpriteIds[gl_i3])
            }]
            .data[1] = 0
        );
    }
}
pub(crate) fn SpriteCB_BallThrow_ShrinkMon(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[5] += 1);
    if crate::gl!(sprite.data[5]) == 11 {
        PlaySE(SE_BALL_TRADE);
    }
    if crate::gl!(
        gSprites[{
            let gl_i4 = crate::gl!(sprite.data[sBattler]);
            crate::gl!(gBattlerSpriteIds[gl_i4])
        }]
        .affineAnimEnded()
    ) != 0
    {
        StartSpriteAnim(sprite, 2);
        crate::gl!(
            gSprites[{
                let gl_i5 = crate::gl!(sprite.data[sBattler]);
                crate::gl!(gBattlerSpriteIds[gl_i5])
            }]
            .set_invisible(TRUE as u16)
        );
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_Close));
    } else {
        crate::gl!(
            gSprites[{
                let gl_i6 = crate::gl!(sprite.data[sBattler]);
                crate::gl!(gBattlerSpriteIds[gl_i6])
            }]
            .data[1] += 0x60
        );
        crate::gl!(
            gSprites[{
                let gl_i7 = crate::gl!(sprite.data[sBattler]);
                crate::gl!(gBattlerSpriteIds[gl_i7])
            }]
            .y2 = (-(crate::gl!(
                gSprites[{
                    let gl_i8 = crate::gl!(sprite.data[sBattler]);
                    crate::gl!(gBattlerSpriteIds[gl_i8])
                }]
                .data[1]
            ) as i32)
                >> 8) as i16
        );
    }
}
pub(crate) fn SpriteCB_BallThrow_Close(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.data[5] += 1);
        if crate::gl!(sprite.data[5]) == 1 {
            crate::gl!(sprite.data[3] = 0);
            crate::gl!(sprite.data[4] = 32);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.y += Cos(0, 32));
            crate::gl!(sprite.y2 = -Cos(0, crate::gl!(sprite.data[4])));
            crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_FallToGround));
        }
    }
}
pub(crate) fn SpriteCB_BallThrow_FallToGround(sprite: &crate::global::Global<Sprite>) {
    let mut r5: u8 = FALSE;
    match crate::gl!(sprite.data[3]) as i32 & 0xFF {
        0 => {
            crate::gl!(sprite.y2 = -Cos(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[4])));
            crate::gl!(sprite.data[5] += 4 + (crate::gl!(sprite.data[3]) >> 8));
            if crate::gl!(sprite.data[5]) >= 64 {
                crate::gl!(sprite.data[4] -= 10);
                crate::gl!(sprite.data[3] += 0x101);
                if crate::gl!(sprite.data[3]) >> 8 == 4 {
                    r5 = TRUE;
                }
                match crate::gl!(sprite.data[3]) >> 8 {
                    1 => {
                        PlaySE(SE_BALL_BOUNCE_1);
                    }
                    2 => {
                        PlaySE(SE_BALL_BOUNCE_2);
                    }
                    3 => {
                        PlaySE(SE_BALL_BOUNCE_3);
                    }
                    _ => {
                        PlaySE(SE_BALL_BOUNCE_4);
                    }
                }
            }
        }
        1 => {
            crate::gl!(sprite.y2 = -Cos(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[4])));
            crate::gl!(sprite.data[5] -= 4 + (crate::gl!(sprite.data[3]) >> 8));
            if crate::gl!(sprite.data[5]) <= 0 {
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.data[3] &= -256);
            }
        }
        _ => {}
    }
    if r5 != 0 {
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.y += Cos(64, 32));
        crate::gl!(sprite.y2 = 0);
        if crate::gl!(sprite.data[7]) == 0 {
            crate::gl!(sprite.callback = Some(SpriteCB_ReleaseMonFromBall));
        } else {
            crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_StartShakes));
            crate::gl!(sprite.data[4] = 1);
            crate::gl!(sprite.data[5] = 0);
        }
    }
}
pub(crate) fn SpriteCB_BallThrow_StartShakes(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[3] += 1);
    if crate::gl!(sprite.data[3]) == 31 {
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.set_affineAnimPaused(TRUE));
        StartSpriteAffineAnim(sprite, 1);
        crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_Shake));
        PlaySE(SE_BALL);
    }
}
pub(crate) fn SpriteCB_BallThrow_Shake(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[3]) as i32 & 0xFF {
        0 | 2 => {
            crate::gl!(sprite.x2 += crate::gl!(sprite.data[4]));
            crate::gl!(sprite.data[5] += crate::gl!(sprite.data[4]));
            crate::gl!(sprite.set_affineAnimPaused(FALSE));
            if crate::gl!(sprite.data[5]) > 3 || crate::gl!(sprite.data[5]) < -3 {
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[5] = 0);
            }
        }
        1 => {
            crate::gl!(sprite.data[5] += 1);
            if crate::gl!(sprite.data[5]) == 1 {
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.data[4] = -crate::gl!(sprite.data[4]));
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.set_affineAnimPaused(FALSE));
                if crate::gl!(sprite.data[4]) < 0 {
                    ChangeSpriteAffineAnim(sprite, 2);
                } else {
                    ChangeSpriteAffineAnim(sprite, 1);
                }
            } else {
                crate::gl!(sprite.set_affineAnimPaused(TRUE));
            }
        }
        3 => {
            crate::gl!(sprite.data[3] += 0x100);
            if crate::gl!(sprite.data[3]) >> 8 == crate::gl!(sprite.data[7]) {
                crate::gl!(sprite.callback = Some(SpriteCB_ReleaseMonFromBall));
            } else {
                if crate::gl!(sprite.data[7]) == 4 && crate::gl!(sprite.data[3]) >> 8 == 3 {
                    crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_StartCaptureMon));
                    crate::gl!(sprite.set_affineAnimPaused(TRUE));
                } else {
                    crate::gl!(sprite.data[3] += 1);
                    crate::gl!(sprite.set_affineAnimPaused(TRUE));
                }
            }
        }
        _ => {
            crate::gl!(sprite.data[5] += 1);
            if crate::gl!(sprite.data[5]) == 31 {
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.data[3] &= -256);
                StartSpriteAffineAnim(sprite, 3);
                if crate::gl!(sprite.data[4]) < 0 {
                    StartSpriteAffineAnim(sprite, 2);
                } else {
                    StartSpriteAffineAnim(sprite, 1);
                }
                PlaySE(SE_BALL);
            }
        }
    }
}
pub(crate) fn Task_PlayCryWhenReleasedFromBall(taskId: u8) {
    let wantedCry: u8 = task_get(taskId, tCryTaskWantedCry) as u8;
    let pan: i8 = task_get(taskId, tCryTaskPan) as i8;
    let species: u16 = task_get(taskId, tCryTaskSpecies) as u16;
    let battler: u8 = task_get(taskId, tCryTaskBattler) as u8;
    let monSpriteId: u8 = task_get(taskId, tCryTaskMonSpriteId) as u8;
    let mon: &crate::global::Global<Pokemon> = crate::global::cell(
        ((task_get(taskId, tCryTaskMonPtr1) as u32) << 16
            | task_get(taskId, tCryTaskMonPtr2) as u16 as u32) as usize as *mut c_void
            as *mut Pokemon,
    );
    'l1: {
        let sw1: i16 = task_get(taskId, tCryTaskState);
        let matched = sw1 == 0
            || sw1 == 1
            || sw1 == 2
            || sw1 == 20
            || sw1 == 3
            || sw1 == 30
            || sw1 == 31
            || sw1 == 32;
        let mut fall = false;
        if sw1 == 0 || !matched {
            if crate::gl!(gSprites[monSpriteId].affineAnimEnded()) != 0 {
                task_set(taskId, tCryTaskState, wantedCry as i16 + 1);
            }
            break 'l1;
        }
        if sw1 == 1 {
            if ShouldPlayNormalMonCry(mon) == TRUE as u32 {
                PlayCry_ByMode(species, pan, CRY_MODE_NORMAL);
            } else {
                PlayCry_ByMode(species, pan, CRY_MODE_WEAK);
            }
            crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(battler)
                    .r())
                .set_waitForCry(FALSE)
            );
            DestroyTask(taskId);
            break 'l1;
        }
        if sw1 == 2 {
            StopCryAndClearCrySongs();
            task_set(taskId, tCryTaskFrames, 3);
            task_set(taskId, tCryTaskState, 20);
            break 'l1;
        }
        if sw1 == 20 {
            if task_get(taskId, tCryTaskFrames) == 0 {
                if ShouldPlayNormalMonCry(mon) == TRUE as u32 {
                    PlayCry_ReleaseDouble(species, pan, CRY_MODE_DOUBLES);
                } else {
                    PlayCry_ReleaseDouble(species, pan, CRY_MODE_WEAK_DOUBLES);
                }
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                        .at(battler)
                        .r())
                    .set_waitForCry(FALSE)
                );
                DestroyTask(taskId);
            } else {
                task_set(taskId, tCryTaskFrames, task_get(taskId, tCryTaskFrames) - 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            task_set(taskId, tCryTaskFrames, 6);
            task_set(taskId, tCryTaskState, 30);
            break 'l1;
        }
        if sw1 == 30 {
            fall = true;
            if task_get(taskId, tCryTaskFrames) != 0 {
                task_set(taskId, tCryTaskFrames, task_get(taskId, tCryTaskFrames) - 1);
                break 'l1;
            }
            task_set(taskId, tCryTaskState, task_get(taskId, tCryTaskState) + 1);
        }
        if fall || sw1 == 31 {
            if IsCryPlayingOrClearCrySongs() == 0 {
                StopCryAndClearCrySongs();
                task_set(taskId, tCryTaskFrames, 3);
                task_set(taskId, tCryTaskState, task_get(taskId, tCryTaskState) + 1);
            }
            break 'l1;
        }
        if sw1 == 32 {
            if task_get(taskId, tCryTaskFrames) != 0 {
                task_set(taskId, tCryTaskFrames, task_get(taskId, tCryTaskFrames) - 1);
                break 'l1;
            }
            if ShouldPlayNormalMonCry(mon) == TRUE as u32 {
                PlayCry_ReleaseDouble(species, pan, CRY_MODE_NORMAL);
            } else {
                PlayCry_ReleaseDouble(species, pan, CRY_MODE_WEAK);
            }
            crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(battler)
                    .r())
                .set_waitForCry(FALSE)
            );
            DestroyTask(taskId);
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_ReleaseMonFromBall(sprite: &crate::global::Global<Sprite>) {
    let battler: u8 = crate::gl!(sprite.data[6]) as u8;
    StartSpriteAnim(sprite, 1);
    let ballId: u32 = ItemIdToBallId(GetBattlerPokeballItemId(battler)) as u32;
    AnimateBallOpenParticles(
        crate::gl!(sprite.x) as u8,
        crate::gl!(sprite.y) as u8 - 5,
        1,
        28,
        ballId as u8,
    );
    crate::gl!(
        sprite.data[0] =
            LaunchBallFadeMonTask(TRUE, crate::gl!(sprite.data[6]) as u8, 14, ballId as u8) as i16
    );
    crate::gl!(sprite.callback = Some(HandleBallAnimEnd));
    if crate::gl!(gMain.inBattle()) != 0 {
        let mut mon: crate::global::Loan<'_, Pokemon> = crate::global::Link::NULL;
        let mut pan: i8 = 0;
        let mut wantedCryCase: u16 = 0;
        if GetBattlerSide(battler) != B_SIDE_PLAYER {
            mon = crate::global::Loan::to(crate::gl!(
                &gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]
            ));
            pan = 25;
        } else {
            mon = crate::global::Loan::to(crate::gl!(
                &gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]
            ));
            pan = -25;
        }
        let species: u16 = GetMonData2(mon.r(), MON_DATA_SPECIES) as u16;
        if (battler == GetBattlerAtPosition(B_POSITION_PLAYER_LEFT)
            || battler == GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT))
            && IsDoubleBattle() != 0
            && crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).introAnimActive()
            ) != 0
        {
            if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0
                && gBattleTypeFlags.get() & BATTLE_TYPE_LINK != 0
            {
                if IsBGMPlaying() != 0 {
                    m4aMPlayStop(crate::gl!(&gMPlayInfo_BGM));
                }
            } else {
                m4aMPlayVolumeControl(crate::gl!(&gMPlayInfo_BGM), TRACKS_ALL, 128);
            }
        }
        if IsDoubleBattle() == 0
            || crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).introAnimActive()
            ) == 0
        {
            wantedCryCase = 0;
        } else if battler == GetBattlerAtPosition(B_POSITION_PLAYER_LEFT)
            || battler == GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT)
        {
            wantedCryCase = 1;
        } else {
            wantedCryCase = 2;
        }
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(battler)
                .r())
            .set_waitForCry(TRUE)
        );
        let taskId: u8 = CreateTask(Some(Task_PlayCryWhenReleasedFromBall), 3);
        task_set(taskId, 0, species as i16);
        task_set(taskId, 1, pan as i16);
        task_set(taskId, tCryTaskWantedCry, wantedCryCase as i16);
        task_set(taskId, tCryTaskBattler, battler as i16);
        task_set(
            taskId,
            tCryTaskMonSpriteId,
            ({
                let gl_i9 = crate::gl!(sprite.data[6]);
                crate::gl!(gBattlerSpriteIds[gl_i9])
            }) as i16,
        );
        task_set(
            taskId,
            tCryTaskMonPtr1,
            (mon.ptr() as usize as u32 >> 16) as i16,
        );
        task_set(taskId, 6, mon.ptr() as usize as u32 as i16);
        task_set(taskId, tCryTaskState, 0);
    }
    StartSpriteAffineAnim(
        crate::gl!(
            &gSprites[{
                let gl_i10 = crate::gl!(sprite.data[6]);
                crate::gl!(gBattlerSpriteIds[gl_i10])
            }]
        ),
        BATTLER_AFFINE_EMERGE,
    );
    if GetBattlerSide(crate::gl!(sprite.data[6]) as u8) == B_SIDE_OPPONENT {
        crate::gl!(
            gSprites[{
                let gl_i11 = crate::gl!(sprite.data[6]);
                crate::gl!(gBattlerSpriteIds[gl_i11])
            }]
            .callback = Some(SpriteCB_OpponentMonFromBall)
        );
    } else {
        crate::gl!(
            gSprites[{
                let gl_i12 = crate::gl!(sprite.data[6]);
                crate::gl!(gBattlerSpriteIds[gl_i12])
            }]
            .callback = Some(SpriteCB_PlayerMonFromBall)
        );
    }
    AnimateSprite(crate::gl!(
        &gSprites[{
            let gl_i13 = crate::gl!(sprite.data[6]);
            crate::gl!(gBattlerSpriteIds[gl_i13])
        }]
    ));
    crate::gl!(
        gSprites[{
            let gl_i14 = crate::gl!(sprite.data[6]);
            crate::gl!(gBattlerSpriteIds[gl_i14])
        }]
        .data[1] = 0x1000
    );
}
pub(crate) fn SpriteCB_BallThrow_StartCaptureMon(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_animPaused(TRUE));
    crate::gl!(sprite.callback = Some(SpriteCB_BallThrow_CaptureMon));
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[5] = 0);
}
pub(crate) fn HandleBallAnimEnd(sprite: &crate::global::Global<Sprite>) {
    let mut affineAnimEnded: u8 = FALSE;
    let battler: u8 = crate::gl!(sprite.data[sBattler]) as u8;
    crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(FALSE as u16));
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].affineAnimEnded()) != 0 {
        StartSpriteAffineAnim(
            crate::gl!(&gSprites[crate::gl!(gBattlerSpriteIds[battler])]),
            BATTLER_AFFINE_NORMAL,
        );
        affineAnimEnded = TRUE;
    } else {
        crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].data[1] -= 288);
        crate::gl!(
            gSprites[crate::gl!(gBattlerSpriteIds[battler])].y2 =
                crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].data[1]) >> 8
        );
    }
    if crate::gl!(sprite.animEnded()) != 0 && affineAnimEnded != 0 {
        crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].y2 = 0);
        gDoingBattleAnim.set(FALSE);
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(battler)
                .r())
            .set_ballAnimActive(FALSE)
        );
        FreeSpriteOamMatrix(sprite);
        DestroySprite(sprite);
        let mut doneBattlers: i32 = 0;
        let mut i: i32 = 0;
        while i < MAX_BATTLERS_COUNT as i32 {
            if crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(i)
                    .r())
                .ballAnimActive()
            ) == FALSE
            {
                doneBattlers += 1;
            }
            i += 1;
        }
        if doneBattlers == MAX_BATTLERS_COUNT as i32 {
            for i in 0..POKEBALL_COUNT {
                FreeBallGfx(i as u8);
            }
        }
    }
}
pub(crate) fn SpriteCB_BallThrow_CaptureMon(sprite: &crate::global::Global<Sprite>) {
    let battler: u8 = crate::gl!(sprite.data[sBattler]) as u8;
    crate::gl!(sprite.data[4] += 1);
    if crate::gl!(sprite.data[4]) == 40 {
    } else if crate::gl!(sprite.data[4]) == 95 {
        gDoingBattleAnim.set(FALSE);
        m4aMPlayAllStop();
        PlaySE(MUS_EVOLVED);
    } else if crate::gl!(sprite.data[4]) == 315 {
        FreeOamMatrix(crate::gl!(
            gSprites[{
                let gl_i15 = crate::gl!(sprite.data[sBattler]);
                crate::gl!(gBattlerSpriteIds[gl_i15])
            }]
            .oam
            .matrixNum()
        ) as u8);
        DestroySprite(crate::gl!(
            &gSprites[{
                let gl_i16 = crate::gl!(sprite.data[sBattler]);
                crate::gl!(gBattlerSpriteIds[gl_i16])
            }]
        ));
        DestroySpriteAndFreeResources(sprite);
        if crate::gl!(gMain.inBattle()) != 0 {
            crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(battler)
                    .r())
                .set_ballAnimActive(FALSE)
            );
        }
    }
}
pub(crate) fn SpriteCB_PlayerMonSendOut_1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 25);
    crate::gl!(
        sprite.data[2] =
            GetBattlerSpriteCoord(crate::gl!(sprite.data[sBattler]) as u8, BATTLER_COORD_X_2)
                as i16
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(
            crate::gl!(sprite.data[sBattler]) as u8,
            BATTLER_COORD_Y_PIC_OFFSET
        ) as i16
            + 24
    );
    crate::gl!(sprite.data[5] = -30);
    crate::gl!(sprite.oam.affineParam = crate::gl!(sprite.data[sBattler]) as u16);
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(SpriteCB_PlayerMonSendOut_2));
}
pub(crate) fn SpriteCB_PlayerMonSendOut_2(sprite: &crate::global::Global<Sprite>) {
    let mut r6: u32 = 0;
    let mut r7: u32 = 0;
    if (crate::gl!(sprite.data[7]) >> 8) as i32 & 0xFF >= 35
        && (crate::gl!(sprite.data[7]) >> 8) as i32 & 0xFF < 80
    {
        if crate::gl!(sprite.oam.affineParam) as i32 & 0xFF00 == 0 {
            r6 = crate::gl!(sprite.data[1]) as u32 & 1;
            r7 = crate::gl!(sprite.data[2]) as u32 & 1;
            crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) / 3) & -2 | r6 as i16);
            crate::gl!(sprite.data[2] = (crate::gl!(sprite.data[2]) / 3) & -2 | r7 as i16);
            StartSpriteAffineAnim(sprite, 4);
        }
        let r4: i16 = crate::gl!(sprite.data[0]);
        AnimTranslateLinear(sprite);
        crate::gl!(sprite.data[7] += crate::gl!(sprite.data[sBattler]) / 3);
        crate::gl!(
            sprite.y2 += Sin(
                crate::gl!(sprite.data[7]) >> 8 & 0xFF,
                crate::gl!(sprite.data[5])
            )
        );
        crate::gl!(sprite.oam.affineParam += 0x100);
        if (crate::gl!(sprite.oam.affineParam) >> 8) as i32 % 3 != 0 {
            crate::gl!(sprite.data[0] = r4);
        } else {
            crate::gl!(sprite.data[0] = r4 - 1);
        }
        if (crate::gl!(sprite.data[7]) >> 8) as i32 & 0xFF >= 80 {
            r6 = crate::gl!(sprite.data[1]) as u32 & 1;
            r7 = crate::gl!(sprite.data[2]) as u32 & 1;
            crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) * 3) & -2 | r6 as i16);
            crate::gl!(sprite.data[2] = (crate::gl!(sprite.data[2]) * 3) & -2 | r7 as i16);
        }
    } else {
        if TranslateAnimHorizontalArc(sprite) != 0 {
            crate::gl!(sprite.x += crate::gl!(sprite.x2));
            crate::gl!(sprite.y += crate::gl!(sprite.y2));
            crate::gl!(sprite.y2 = 0);
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.data[sBattler] = crate::gl!(sprite.oam.affineParam) as i16 & 0xFF);
            crate::gl!(sprite.data[0] = 0);
            if IsDoubleBattle() != 0
                && crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).introAnimActive()
                ) != 0
                && crate::gl!(sprite.data[sBattler])
                    == GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT) as i16
            {
                crate::gl!(sprite.callback = Some(SpriteCB_ReleaseMon2FromBall));
            } else {
                crate::gl!(sprite.callback = Some(SpriteCB_ReleaseMonFromBall));
            }
            StartSpriteAffineAnim(sprite, 0);
        }
    }
}
pub(crate) fn SpriteCB_ReleaseMon2FromBall(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] += 1);
        t1
    }) > 24
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_ReleaseMonFromBall));
    }
}
pub(crate) fn SpriteCB_OpponentMonSendOut(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[0]) > 15 {
        crate::gl!(sprite.data[0] = 0);
        if IsDoubleBattle() != 0
            && crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).introAnimActive()
            ) != 0
            && crate::gl!(sprite.data[sBattler])
                == GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT) as i16
        {
            crate::gl!(sprite.callback = Some(SpriteCB_ReleaseMon2FromBall));
        } else {
            crate::gl!(sprite.callback = Some(SpriteCB_ReleaseMonFromBall));
        }
    }
}
fn AnimateBallOpenParticlesForPokeball(x: u8, y: u8, kindOfStars: u8, subpriority: u8) -> u8 {
    AnimateBallOpenParticles(x, y, kindOfStars, subpriority, BALL_POKE)
}
fn LaunchBallFadeMonTaskForPokeball(
    unFadeLater: u8,
    spritePalNum: u8,
    selectedPalettes: u32,
) -> u8 {
    LaunchBallFadeMonTask(unFadeLater, spritePalNum, selectedPalettes, BALL_POKE)
}
pub fn CreatePokeballSpriteToReleaseMon(
    monSpriteId: u8,
    monPalNum: u8,
    x: u8,
    y: u8,
    oamPriority: u8,
    subpriority: u8,
    delay: u8,
    fadePalettes: u32,
    species: u16,
) {
    LoadCompressedSpriteSheetUsingHeap(crate::global::Rom::of(&gBallSpriteSheets[0]).link().r());
    LoadCompressedSpritePaletteUsingHeap(
        crate::global::Rom::of(&gBallSpritePalettes[0]).link().r(),
    );
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&gBallSpriteTemplates[0]),
        x as i16,
        y as i16,
        subpriority,
    );
    {
        let gl_i17 = sMonSpriteId;
        crate::gl!(gSprites[spriteId].data[gl_i17] = monSpriteId as i16)
    };
    {
        let gl_i18 = sFinalMonX;
        crate::gl!(gSprites[spriteId].data[gl_i18] = crate::gl!(gSprites[monSpriteId].x))
    };
    {
        let gl_i19 = sFinalMonY;
        crate::gl!(gSprites[spriteId].data[gl_i19] = crate::gl!(gSprites[monSpriteId].y))
    };
    crate::gl!(gSprites[monSpriteId].x = x as i16);
    crate::gl!(gSprites[monSpriteId].y = y as i16);
    {
        let gl_i20 = sSpecies;
        crate::gl!(gSprites[monSpriteId].data[gl_i20] = species as i16)
    };
    {
        let gl_i21 = sDelay;
        crate::gl!(gSprites[spriteId].data[gl_i21] = delay as i16)
    };
    {
        let gl_i22 = sMonPalNum;
        crate::gl!(gSprites[spriteId].data[gl_i22] = monPalNum as i16)
    };
    {
        let gl_i23 = sFadePalsLo;
        crate::gl!(gSprites[spriteId].data[gl_i23] = fadePalettes as i16)
    };
    {
        let gl_i24 = sFadePalsHi;
        crate::gl!(gSprites[spriteId].data[gl_i24] = (fadePalettes >> 16) as i16)
    };
    crate::gl!(gSprites[spriteId].oam.set_priority(oamPriority as u16));
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PokeballReleaseMon));
    crate::gl!(gSprites[monSpriteId].set_invisible(TRUE as u16));
}
pub(crate) fn SpriteCB_PokeballReleaseMon(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) == 0 {
        let mut subpriority: u8 = 0;
        let spriteId: u8 = crate::gl!(sprite.data[sMonSpriteId]) as u8;
        let monPalNum: u8 = crate::gl!(sprite.data[sMonPalNum]) as u8;
        let selectedPalettes: u32 = crate::gl!(sprite.data[sFadePalsLo]) as u16 as u32
            | (crate::gl!(sprite.data[sFadePalsHi]) as u16 as u32) << 16;
        if crate::gl!(sprite.subpriority) != 0 {
            subpriority = crate::gl!(sprite.subpriority) - 1;
        } else {
            subpriority = 0;
        }
        StartSpriteAnim(sprite, 1);
        AnimateBallOpenParticlesForPokeball(
            crate::gl!(sprite.x) as u8,
            crate::gl!(sprite.y) as u8 - 5,
            crate::gl!(sprite.oam.priority()) as u8,
            subpriority,
        );
        crate::gl!(
            sprite.data[1] =
                LaunchBallFadeMonTaskForPokeball(TRUE, monPalNum, selectedPalettes) as i16
        );
        crate::gl!(sprite.callback = Some(SpriteCB_ReleasedMonFlyOut));
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
        StartSpriteAffineAnim(crate::gl!(&gSprites[spriteId]), BATTLER_AFFINE_EMERGE);
        AnimateSprite(crate::gl!(&gSprites[spriteId]));
        crate::gl!(gSprites[spriteId].data[1] = 0x1000);
        crate::gl!(sprite.data[sTrigIdx] = 0);
    } else {
        crate::gl!(sprite.data[1] -= 1);
    }
}
pub(crate) fn SpriteCB_ReleasedMonFlyOut(sprite: &crate::global::Global<Sprite>) {
    let mut emergeAnimFinished: u8 = FALSE;
    let mut atFinalPosition: u8 = FALSE;
    let monSpriteId: u8 = crate::gl!(sprite.data[sMonSpriteId]) as u8;
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if crate::gl!(gSprites[monSpriteId].affineAnimEnded()) != 0 {
        StartSpriteAffineAnim(crate::gl!(&gSprites[monSpriteId]), BATTLER_AFFINE_NORMAL);
        emergeAnimFinished = TRUE;
    }
    x = ((crate::gl!(sprite.data[sFinalMonX]) as i32 - crate::gl!(sprite.x) as i32)
        * crate::gl!(sprite.data[7]) as i32
        / 128) as u16
        + crate::gl!(sprite.x) as u16;
    y = ((crate::gl!(sprite.data[sFinalMonY]) as i32 - crate::gl!(sprite.y) as i32)
        * crate::gl!(sprite.data[7]) as i32
        / 128) as u16
        + crate::gl!(sprite.y) as u16;
    crate::gl!(gSprites[monSpriteId].x = x as i16);
    crate::gl!(gSprites[monSpriteId].y = y as i16);
    if crate::gl!(sprite.data[7]) < 128 {
        let sine: i16 = -((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(sprite.data[7]) as u8]
            / 8);
        crate::gl!(sprite.data[7] += 4);
        crate::gl!(gSprites[monSpriteId].x2 = sine);
        crate::gl!(gSprites[monSpriteId].y2 = sine);
    } else {
        crate::gl!(gSprites[monSpriteId].x = crate::gl!(sprite.data[sFinalMonX]));
        crate::gl!(gSprites[monSpriteId].y = crate::gl!(sprite.data[sFinalMonY]));
        crate::gl!(gSprites[monSpriteId].x2 = 0);
        crate::gl!(gSprites[monSpriteId].y2 = 0);
        atFinalPosition = TRUE;
    }
    if crate::gl!(sprite.animEnded()) != 0 && emergeAnimFinished != 0 && atFinalPosition != 0 {
        if crate::gl!(gSprites[monSpriteId].data[7]) == SPECIES_EGG as i16 {
            DoMonFrontSpriteAnimation(
                crate::global::Loan::to(crate::gl!(&gSprites[monSpriteId])),
                crate::gl!(gSprites[monSpriteId].data[7]) as u16,
                TRUE,
                0,
            );
        } else {
            DoMonFrontSpriteAnimation(
                crate::global::Loan::to(crate::gl!(&gSprites[monSpriteId])),
                crate::gl!(gSprites[monSpriteId].data[7]) as u16,
                0,
                0,
            );
        }
        DestroySpriteAndFreeResources(sprite);
    }
}
pub fn CreateTradePokeballSprite(
    monSpriteId: u8,
    monPalNum: u8,
    x: u8,
    y: u8,
    oamPriority: u8,
    subPriority: u8,
    delay: u8,
    fadePalettes: u32,
) -> u8 {
    LoadCompressedSpriteSheetUsingHeap(crate::global::Rom::of(&gBallSpriteSheets[0]).link().r());
    LoadCompressedSpritePaletteUsingHeap(
        crate::global::Rom::of(&gBallSpritePalettes[0]).link().r(),
    );
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&gBallSpriteTemplates[0]),
        x as i16,
        y as i16,
        subPriority,
    );
    {
        let gl_i25 = sMonSpriteId;
        crate::gl!(gSprites[spriteId].data[gl_i25] = monSpriteId as i16)
    };
    {
        let gl_i26 = sDelay;
        crate::gl!(gSprites[spriteId].data[gl_i26] = delay as i16)
    };
    {
        let gl_i27 = sMonPalNum;
        crate::gl!(gSprites[spriteId].data[gl_i27] = monPalNum as i16)
    };
    {
        let gl_i28 = sFadePalsLo;
        crate::gl!(gSprites[spriteId].data[gl_i28] = fadePalettes as i16)
    };
    {
        let gl_i29 = sFadePalsHi;
        crate::gl!(gSprites[spriteId].data[gl_i29] = (fadePalettes >> 16) as i16)
    };
    crate::gl!(gSprites[spriteId].oam.set_priority(oamPriority as u16));
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_TradePokeball));
    spriteId
}
pub(crate) fn SpriteCB_TradePokeball(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) == 0 {
        let mut subpriority: u8 = 0;
        let monSpriteId: u8 = crate::gl!(sprite.data[sMonSpriteId]) as u8;
        let monPalNum: u8 = crate::gl!(sprite.data[sMonPalNum]) as u8;
        let selectedPalettes: u32 = crate::gl!(sprite.data[sFadePalsLo]) as u16 as u32
            | (crate::gl!(sprite.data[sFadePalsHi]) as u16 as u32) << 16;
        if crate::gl!(sprite.subpriority) != 0 {
            subpriority = crate::gl!(sprite.subpriority) - 1;
        } else {
            subpriority = 0;
        }
        StartSpriteAnim(sprite, 1);
        AnimateBallOpenParticlesForPokeball(
            crate::gl!(sprite.x) as u8,
            crate::gl!(sprite.y) as u8 - 5,
            crate::gl!(sprite.oam.priority()) as u8,
            subpriority,
        );
        crate::gl!(
            sprite.data[1] =
                LaunchBallFadeMonTaskForPokeball(TRUE, monPalNum, selectedPalettes) as i16
        );
        crate::gl!(sprite.callback = Some(SpriteCB_TradePokeballSendOff));
        StartSpriteAffineAnim(crate::gl!(&gSprites[monSpriteId]), BATTLER_AFFINE_RETURN);
        AnimateSprite(crate::gl!(&gSprites[monSpriteId]));
        crate::gl!(gSprites[monSpriteId].data[1] = 0);
    } else {
        crate::gl!(sprite.data[1] -= 1);
    }
}
pub(crate) fn SpriteCB_TradePokeballSendOff(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sTimer] += 1);
    if crate::gl!(sprite.data[sTimer]) == 11 {
        PlaySE(SE_BALL_TRADE);
    }
    let monSpriteId: u8 = crate::gl!(sprite.data[sMonSpriteId]) as u8;
    if crate::gl!(gSprites[monSpriteId].affineAnimEnded()) != 0 {
        StartSpriteAnim(sprite, 2);
        crate::gl!(gSprites[monSpriteId].set_invisible(TRUE as u16));
        crate::gl!(sprite.data[sTimer] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_TradePokeballEnd));
    } else {
        crate::gl!(gSprites[monSpriteId].data[1] += 96);
        crate::gl!(
            gSprites[monSpriteId].y2 =
                (-(crate::gl!(gSprites[monSpriteId].data[1]) as i32) >> 8) as i16
        );
    }
}
pub(crate) fn SpriteCB_TradePokeballEnd(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
fn DestroySpriteAndFreeResources_Ball(sprite: &crate::global::Global<Sprite>) {
    DestroySpriteAndFreeResources(sprite);
}
pub fn StartHealthboxSlideIn(battler: u8) {
    let healthboxSprite: &crate::global::Global<Sprite> =
        crate::gl!(&gSprites[crate::gl!(gHealthboxSpriteIds[battler])]);
    crate::gl!(healthboxSprite.data[sSpeedX] = 5);
    crate::gl!(healthboxSprite.data[sSpeedY] = 0);
    crate::gl!(healthboxSprite.x2 = 0x73);
    crate::gl!(healthboxSprite.y2 = 0);
    crate::gl!(healthboxSprite.callback = Some(SpriteCB_HealthboxSlideIn));
    if GetBattlerSide(battler) != B_SIDE_PLAYER {
        crate::gl!(healthboxSprite.data[sSpeedX] = -crate::gl!(healthboxSprite.data[sSpeedX]));
        crate::gl!(healthboxSprite.data[sSpeedY] = -crate::gl!(healthboxSprite.data[sSpeedY]));
        crate::gl!(healthboxSprite.x2 = -crate::gl!(healthboxSprite.x2));
        crate::gl!(healthboxSprite.y2 = -crate::gl!(healthboxSprite.y2));
    }
    crate::gl!(gSprites[crate::gl!(healthboxSprite.data[5])].callback)
        .unwrap_or_else(|| crate::c::missing())({
        let gl_i30 = crate::gl!(healthboxSprite.data[5]);
        crate::gl!(&gSprites[gl_i30])
    });
    if GetBattlerPosition(battler) == B_POSITION_PLAYER_RIGHT {
        crate::gl!(healthboxSprite.callback = Some(SpriteCB_HealthboxSlideInDelayed));
    }
}
pub(crate) fn SpriteCB_HealthboxSlideInDelayed(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sDelayTimer] += 1);
    if crate::gl!(sprite.data[sDelayTimer]) == 20 {
        crate::gl!(sprite.data[sDelayTimer] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_HealthboxSlideIn));
    }
}
pub(crate) fn SpriteCB_HealthboxSlideIn(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 -= crate::gl!(sprite.data[sSpeedX]));
    crate::gl!(sprite.y2 -= crate::gl!(sprite.data[sSpeedY]));
    if crate::gl!(sprite.x2) == 0 && crate::gl!(sprite.y2) == 0 {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub fn DoHitAnimHealthboxEffect(battler: u8) {
    let spriteId: u8 = CreateInvisibleSpriteWithCallback(Some(SpriteCB_HitAnimHealthoxEffect));
    crate::gl!(gSprites[spriteId].data[0] = 1);
    crate::gl!(gSprites[spriteId].data[1] = crate::gl!(gHealthboxSpriteIds[battler]) as i16);
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_HitAnimHealthoxEffect));
}
pub(crate) fn SpriteCB_HitAnimHealthoxEffect(sprite: &crate::global::Global<Sprite>) {
    let r1: u8 = crate::gl!(sprite.data[1]) as u8;
    crate::gl!(gSprites[r1].y2 = crate::gl!(sprite.data[0]));
    crate::gl!(sprite.data[0] = -crate::gl!(sprite.data[0]));
    crate::gl!(sprite.data[2] += 1);
    if crate::gl!(sprite.data[2]) == 21 {
        crate::gl!(gSprites[r1].x2 = 0);
        crate::gl!(gSprites[r1].y2 = 0);
        DestroySprite(sprite);
    }
}
pub fn LoadBallGfx(ballId: u8) {
    let mut var: u16 = 0;
    if GetSpriteTileStartByTag(gBallSpriteSheets[ballId].tag) == 0xFFFF {
        LoadCompressedSpriteSheetUsingHeap(
            crate::global::Rom::of(&gBallSpriteSheets[ballId])
                .link()
                .r(),
        );
        LoadCompressedSpritePaletteUsingHeap(
            crate::global::Rom::of(&gBallSpritePalettes[ballId])
                .link()
                .r(),
        );
    }
    match ballId {
        BALL_DIVE | BALL_LUXURY | BALL_PREMIER => {}
        _ => {
            var = GetSpriteTileStartByTag(gBallSpriteSheets[ballId].tag);
            LZDecompressVram(
                crate::global::Link::table(&crate::data::graphics::gOpenPokeballGfx),
                crate::global::Link::<u8>::video((0x6010100 + var as i32 * 32) as usize).cast(),
            );
        }
    }
}
pub fn FreeBallGfx(ballId: u8) {
    FreeSpriteTilesByTag(gBallSpriteSheets[ballId].tag);
    FreeSpritePaletteByTag(gBallSpritePalettes[ballId].tag);
}
fn GetBattlerPokeballItemId(battler: u8) -> u16 {
    if GetBattlerSide(battler) == B_SIDE_PLAYER {
        return GetMonData2(
            crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
            MON_DATA_POKEBALL,
        ) as u16;
    } else {
        return GetMonData2(
            crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
            MON_DATA_POKEBALL,
        ) as u16;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
