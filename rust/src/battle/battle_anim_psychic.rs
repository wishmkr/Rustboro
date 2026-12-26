//! Translated from `src/battle_anim_psychic.c` by tools/rustport/c2rs.py.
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
    unused_assignments
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    BattleAnimAdjustPanning, DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible,
    IsContest, MoveBattlerSpriteToBG, ResetBattleAnimBg, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    CloneBattlerSpriteWithBlend, DestroySpriteAndMatrix, DestroySpriteWithActiveSheet,
    GetAnimBattlerSpriteId, GetBattlerAtPosition, GetBattlerSide, GetBattlerSpriteBGPriorityRank,
    GetBattlerSpriteCoord, GetBattlerSpriteCoordAttr, GetBattlerYCoordWithElevation,
    InitAnimArcTranslation, InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget, IsDoubleBattle,
    PrepareAffineAnimInTaskData, ResetSpriteRotScale, RunAffineAnimFromTaskData,
    RunStoredCallbackWhenAnimEnds, SetBattlerSpriteYOffsetFromOtherYScale, SetSpriteRotScale,
    StoreSpriteCallbackInData6, TranslateAnimHorizontalArc,
};
use crate::battle_main::gBattlerSpriteIds;
use crate::battle_main::{gBattle_BG1_X, gBattle_BG2_X};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::palette::gPlttBufferFaded;
use crate::sound::PlaySE12WithPanning;
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::ChangeSpriteAffineAnim;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{AllocOamMatrix, FreeOamMatrix, IndexOfSpritePaletteTag};
use crate::task::gTasks;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
}
// Data tables (translate with cdata.py): sAffineAnim_PsychUpSpiral sAffineAnims_PsychUpSpiral gPsychUpSpiralSpriteTemplate gLightScreenWallSpriteTemplate gReflectWallSpriteTemplate gMirrorCoatWallSpriteTemplate gBarrierWallSpriteTemplate gMagicCoatWallSpriteTemplate sAnim_ReflectSparkle sAnims_ReflectSparkle gReflectSparkleSpriteTemplate sAnim_SpecialScreenSparkle sAnims_SpecialScreenSparkle gSpecialScreenSparkleSpriteTemplate gGoldRingSpriteTemplate sAnim_BentSpoon_0 sAnim_BentSpoon_1 sAnims_BentSpoon gBentSpoonSpriteTemplate sAnim_QuestionMark sAnims_QuestionMark sAffineAnim_QuestionMark sAffineAnims_QuestionMark gQuestionMarkSpriteTemplate sAffineAnim_MeditateStretchAttacker sAffineAnim_Teleport gImprisonOrbSpriteTemplate gRedXSpriteTemplate sAffineAnim_SkillSwapOrb_0 sAffineAnim_SkillSwapOrb_1 sAffineAnim_SkillSwapOrb_2 sAffineAnim_SkillSwapOrb_3 sAffineAnims_SkillSwapOrb gSkillSwapOrbSpriteTemplate sAffineAnim_LusterPurgeCircle sAffineAnims_LusterPurgeCircle gLusterPurgeCircleSpriteTemplate sAffineAnim_PsychoBoostOrb_0 sAffineAnim_PsychoBoostOrb_1 sAffineAnims_PsychoBoostOrb gPsychoBoostOrbSpriteTemplate

static gImprisonOrbSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_psychic::gImprisonOrbSpriteTemplate).cast());
static gSkillSwapOrbSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_psychic::gSkillSwapOrbSpriteTemplate).cast());
static sAffineAnim_MeditateStretchAttacker: Table<CArray<AffineAnimCmd, 4>> = Table(
    (&raw const crate::data::battle_anim_psychic::sAffineAnim_MeditateStretchAttacker).cast(),
);
static sAffineAnim_Teleport: Table<CArray<AffineAnimCmd, 3>> =
    Table((&raw const crate::data::battle_anim_psychic::sAffineAnim_Teleport).cast());
static sAffineAnims_QuestionMark: Table<CArray<crate::global::Rom<AffineAnimCmd>, 1>> =
    Table((&raw const crate::data::battle_anim_psychic::sAffineAnims_QuestionMark).cast());

pub(crate) fn AnimDefensiveWall(sprite: crate::global::Ref<Sprite>) {
    let isContest: u8 = IsContest();
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER || isContest != 0 {
        crate::gl!(sprite.oam.set_priority(2));
        crate::gl!(sprite.subpriority = 200);
    }
    if isContest == 0 {
        let mut battlerCopy: u8 = 0;
        let mut battler: u8 = {
            battlerCopy = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
            battlerCopy
        };
        let rank: u8 = GetBattlerSpriteBGPriorityRank(battler);
        let var0: i32 = 1;
        let toBG_2: u8 = (rank as i32 ^ var0 != 0) as u8;
        if IsBattlerSpriteVisible(battler) != 0 {
            MoveBattlerSpriteToBG(battler, toBG_2, FALSE);
        }
        battler = battlerCopy ^ 2;
        if IsBattlerSpriteVisible(battler) != 0 {
            MoveBattlerSpriteToBG(battler, toBG_2 ^ var0 as u8, FALSE);
        }
    }
    if isContest == 0 && IsDoubleBattle() != 0 {
        if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
            crate::gl!(sprite.x = 72);
            crate::gl!(sprite.y = 80);
        } else {
            crate::gl!(sprite.x = 176);
            crate::gl!(sprite.y = 40);
        }
    } else {
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
        }
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
                + crate::gl!(gBattleAnimArgs[0])
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
                + crate::gl!(gBattleAnimArgs[1])
        );
    }
    crate::gl!(
        sprite.data[0] =
            0x100 + IndexOfSpritePaletteTag(crate::gl!(gBattleAnimArgs[2]) as u16) as i16 * 16
    );
    if isContest != 0 {
        crate::gl!(sprite.y += 9);
        crate::gl!(sprite.callback = Some(AnimDefensiveWall_Step2));
        crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
    } else {
        crate::gl!(sprite.callback = Some(AnimDefensiveWall_Step1));
    }
}
pub(crate) fn AnimDefensiveWall_Step1(sprite: crate::global::Ref<Sprite>) {
    let mut battler: u8 = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
    if crate::gl!(sprite.data[7]) == 0 {
        crate::gl!(sprite.data[7] = 1);
        return;
    }
    if IsBattlerSpriteVisible(battler) != 0 {
        crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(TRUE as u16));
    }
    battler ^= 2;
    if IsBattlerSpriteVisible(battler) != 0 {
        crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(TRUE as u16));
    }
    crate::gl!(sprite.callback = Some(AnimDefensiveWall_Step2));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimDefensiveWall_Step2(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (16 - crate::gl!(sprite.data[3]) as u16) << 8 | crate::gl!(sprite.data[3]) as u16,
    );
    if crate::gl!(sprite.data[3]) == 13 {
        crate::gl!(sprite.callback = Some(AnimDefensiveWall_Step3));
    } else {
        crate::gl!(sprite.data[3] += 1);
    }
}
pub(crate) fn AnimDefensiveWall_Step3(sprite: &crate::global::Global<Sprite>) {
    let mut color: u16 = 0;
    let mut startOffset: u16 = 0;
    let mut i: i32 = 0;
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) == 2
    {
        crate::gl!(sprite.data[1] = 0);
        startOffset = crate::gl!(sprite.data[0]) as u16;
        color = {
            let gl_i0 = startOffset as i32 + 8;
            crate::gl!(gPlttBufferFaded[gl_i0])
        };
        i = 8;
        while i > 0 {
            {
                let gl_v = {
                    let gl_i2 = startOffset as i32 + i - 1;
                    crate::gl!(gPlttBufferFaded[gl_i2])
                };
                let gl_i1 = startOffset as i32 + i;
                crate::gl!(gPlttBufferFaded[gl_i1] = gl_v)
            };
            i -= 1;
        }
        {
            let gl_v = color;
            let gl_i3 = startOffset as i32 + 1;
            crate::gl!(gPlttBufferFaded[gl_i3] = gl_v)
        };
        if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) == 16
        {
            crate::gl!(sprite.callback = Some(AnimDefensiveWall_Step4));
        }
    }
}
pub(crate) fn AnimDefensiveWall_Step4(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (16 - crate::gl!(sprite.data[3]) as u16) << 8 | crate::gl!(sprite.data[3]) as u16,
    );
    if ({
        crate::gl!(sprite.data[3] -= 1);
        crate::gl!(sprite.data[3])
    }) == -1
    {
        if IsContest() == 0 {
            let mut battlerCopy: u8 = 0;
            let mut battler: u8 = {
                battlerCopy = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
                battlerCopy
            };
            if IsBattlerSpriteVisible(battler) != 0 {
                crate::gl!(
                    gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(FALSE as u16)
                );
            }
            battler = battlerCopy ^ 2;
            if IsBattlerSpriteVisible(battler) != 0 {
                crate::gl!(
                    gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(FALSE as u16)
                );
            }
        }
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(AnimDefensiveWall_Step5));
    }
}
pub(crate) fn AnimDefensiveWall_Step5(sprite: &crate::global::Global<Sprite>) {
    if IsContest() == 0 {
        let mut battlerCopy: u8 = 0;
        let mut battler: u8 = {
            battlerCopy = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
            battlerCopy
        };
        let rank: u8 = GetBattlerSpriteBGPriorityRank(battler);
        let var0: i32 = 1;
        let toBG2: u8 = (rank as i32 ^ var0 != 0) as u8;
        if IsBattlerSpriteVisible(battler) != 0 {
            ResetBattleAnimBg(toBG2);
        }
        battler = battlerCopy ^ 2;
        if IsBattlerSpriteVisible(battler) != 0 {
            ResetBattleAnimBg(toBG2 ^ var0 as u8);
        }
    }
    crate::gl!(sprite.callback = Some(DestroyAnimSprite));
}
pub(crate) fn AnimWallSparkle(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        let ignoreOffsets: u32 = crate::gl!(gBattleAnimArgs[3]) as u32;
        let mut respectMonPicOffsets: u8 = FALSE;
        if ignoreOffsets == 0 {
            respectMonPicOffsets = TRUE;
        }
        if IsContest() == 0 && IsDoubleBattle() != 0 {
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(sprite.x = 72 - crate::gl!(gBattleAnimArgs[0]));
                crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[1]) + 80);
            } else {
                crate::gl!(sprite.x = crate::gl!(gBattleAnimArgs[0]) + 176);
                crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[1]) + 40);
            }
        } else {
            if crate::gl!(gBattleAnimArgs[2]) == ANIM_ATTACKER as i16 {
                InitSpritePosToAnimAttacker(sprite, respectMonPicOffsets);
            } else {
                InitSpritePosToAnimTarget(sprite, respectMonPicOffsets);
            }
        }
        crate::gl!(sprite.data[0] += 1);
    } else {
        if crate::gl!(sprite.animEnded()) != 0 || crate::gl!(sprite.affineAnimEnded()) != 0 {
            DestroySpriteAndMatrix(sprite);
        }
    }
}
pub(crate) fn AnimBentSpoon(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        StartSpriteAnim(sprite, 1);
        crate::gl!(sprite.x -= 40);
        crate::gl!(sprite.y += 10);
        crate::gl!(sprite.data[1] = -1);
    } else {
        crate::gl!(sprite.x += 40);
        crate::gl!(sprite.y -= 10);
        crate::gl!(sprite.data[1] = 1);
    }
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
}
pub(crate) fn AnimQuestionMark(sprite: &crate::global::Global<Sprite>) {
    let mut x: i16 =
        GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_WIDTH) / 2;
    let y: i16 =
        GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_HEIGHT) / -2;
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
        x = -x;
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16 + x
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16 + y
    );
    if crate::gl!(sprite.y) < 16 {
        crate::gl!(sprite.y = 16);
    }
    StoreSpriteCallbackInData6(sprite, Some(AnimQuestionMark_Step1));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
}
pub(crate) fn AnimQuestionMark_Step1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(sprite.affineAnims = crate::global::Rom::of(&sAffineAnims_QuestionMark[0]));
    crate::gl!(sprite.data[0] = 0);
    InitSpriteAffineAnim(sprite);
    crate::gl!(sprite.callback = Some(AnimQuestionMark_Step2));
}
pub(crate) fn AnimQuestionMark_Step2(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            if crate::gl!(sprite.affineAnimEnded()) != 0 {
                FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
                crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
                crate::gl!(sprite.data[1] = 18);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 if ({
            crate::gl!(sprite.data[1] -= 1);
            crate::gl!(sprite.data[1])
        }) == -1 =>
        {
            DestroyAnimSprite(sprite);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_MeditateStretchAttacker(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    crate::gl!(task.data[0] = spriteId as i16);
    PrepareAffineAnimInTaskData(
        task,
        spriteId,
        crate::global::Link::first(&sAffineAnim_MeditateStretchAttacker),
    );
    crate::gl!(task.func = Some(AnimTask_MeditateStretchAttacker_Step));
}
pub(crate) fn AnimTask_MeditateStretchAttacker_Step(taskId: u8) {
    if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_Teleport(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    crate::gl!(task.data[0] = spriteId as i16);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 0);
    crate::gl!(
        task.data[3] = (if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            4
        } else {
            8
        }) as i16
    );
    PrepareAffineAnimInTaskData(
        task,
        crate::gl!(task.data[0]) as u8,
        crate::global::Link::first(&sAffineAnim_Teleport),
    );
    crate::gl!(task.func = Some(AnimTask_Teleport_Step));
}
pub(crate) fn AnimTask_Teleport_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[1]) {
        0 => {
            RunAffineAnimFromTaskData(task);
            if ({
                crate::gl!(task.data[2] += 1);
                crate::gl!(task.data[2])
            }) > 19
            {
                crate::gl!(task.data[1] += 1);
            }
        }
        1 => {
            if crate::gl!(task.data[3]) != 0 {
                {
                    let gl_i0 = crate::gl!(task.data[0]);
                    crate::gl!(gSprites[gl_i0].y2 -= 8)
                };
                crate::gl!(task.data[3] -= 1);
            } else {
                crate::gl!(gSprites[crate::gl!(task.data[0])].set_invisible(TRUE as u16));
                {
                    let gl_i1 = crate::gl!(task.data[0]);
                    crate::gl!(gSprites[gl_i1].x = 272)
                };
                ResetSpriteRotScale(crate::gl!(task.data[0]) as u8);
                DestroyAnimVisualTask(taskId);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ImprisonOrbs(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[3] = 16);
    crate::gl!(task.data[4] = 0);
    crate::gl!(
        task.data[13] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        task.data[14] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    let var0: u16 =
        (GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_WIDTH) / 3) as u16;
    let var1: u16 =
        (GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_HEIGHT) / 3)
            as u16;
    crate::gl!(task.data[12] = (if var0 > var1 { var0 } else { var1 }) as i16);
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, 16);
    crate::gl!(task.func = Some(AnimTask_ImprisonOrbs_Step));
}
pub(crate) fn AnimTask_ImprisonOrbs_Step(taskId: u8) {
    let mut spriteId: u8 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 8
            {
                crate::gl!(task.data[1] = 0);
                spriteId = CreateSprite(
                    crate::global::Rom::of(&*gImprisonOrbSpriteTemplate),
                    crate::gl!(task.data[13]),
                    crate::gl!(task.data[14]),
                    0,
                );
                crate::gl!(task.data[crate::gl!(task.data[2]) as i32 + 8] = spriteId as i16);
                if spriteId != MAX_SPRITES {
                    match crate::gl!(task.data[2]) {
                        0 => {
                            crate::gl!(gSprites[spriteId].x2 = crate::gl!(task.data[12]));
                            crate::gl!(gSprites[spriteId].y2 = -crate::gl!(task.data[12]));
                        }
                        1 => {
                            crate::gl!(gSprites[spriteId].x2 = -crate::gl!(task.data[12]));
                            crate::gl!(gSprites[spriteId].y2 = crate::gl!(task.data[12]));
                        }
                        2 => {
                            crate::gl!(gSprites[spriteId].x2 = crate::gl!(task.data[12]));
                            crate::gl!(gSprites[spriteId].y2 = crate::gl!(task.data[12]));
                        }
                        3 => {
                            crate::gl!(gSprites[spriteId].x2 = -crate::gl!(task.data[12]));
                            crate::gl!(gSprites[spriteId].y2 = -crate::gl!(task.data[12]));
                        }
                        _ => {}
                    }
                }
                if ({
                    crate::gl!(task.data[2] += 1);
                    crate::gl!(task.data[2])
                }) == 5
                {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        1 => {
            if crate::gl!(task.data[1]) as i32 & 1 != 0 {
                crate::gl!(task.data[3] -= 1);
            } else {
                crate::gl!(task.data[4] += 1);
            }
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (crate::gl!(task.data[4]) as u16) << 8 | crate::gl!(task.data[3]) as u16,
            );
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 32
            {
                for i in 8..13u16 {
                    if crate::gl!(task.data[i]) != MAX_SPRITES as i16 {
                        DestroySprite({
                            let gl_i2 = crate::gl!(task.data[i]);
                            crate::gl!(&gSprites[gl_i2])
                        });
                    }
                }
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(task.data[0] += 1);
        }
        3 => {
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimRedX_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) as i32 > crate::gl!(sprite.data[0]) as i32 - 10 {
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.data[1]) as u16 & 1));
    }
    if crate::gl!(sprite.data[1]) == crate::gl!(sprite.data[0]) {
        DestroyAnimSprite(sprite);
    }
    crate::gl!(sprite.data[1] += 1);
}
pub(crate) fn AnimRedX(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.callback = Some(AnimRedX_Step));
}
#[unsafe(no_mangle)]
pub fn AnimTask_SkillSwap(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if IsContest() != 0 {
        if crate::gl!(gBattleAnimArgs[0]) == ANIM_TARGET as i16 {
            crate::gl!(task.data[10] = -10);
            crate::gl!(
                task.data[11] =
                    GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_RIGHT)
                        - 8
            );
            crate::gl!(
                task.data[12] =
                    GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_TOP) + 8
            );
            crate::gl!(
                task.data[13] =
                    GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_RIGHT)
                        - 8
            );
            crate::gl!(
                task.data[14] =
                    GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_TOP)
                        + 8
            );
        } else {
            crate::gl!(task.data[10] = 10);
            crate::gl!(
                task.data[11] =
                    GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_LEFT)
                        + 8
            );
            crate::gl!(
                task.data[12] =
                    GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_BOTTOM)
                        - 8
            );
            crate::gl!(
                task.data[13] =
                    GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_LEFT) + 8
            );
            crate::gl!(
                task.data[14] =
                    GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_BOTTOM)
                        - 8
            );
        }
    } else {
        if crate::gl!(gBattleAnimArgs[0]) == 1 {
            crate::gl!(task.data[10] = -10);
            crate::gl!(
                task.data[11] =
                    GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_LEFT) + 8
            );
            crate::gl!(
                task.data[12] =
                    GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_TOP) + 8
            );
            crate::gl!(
                task.data[13] =
                    GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_LEFT)
                        + 8
            );
            crate::gl!(
                task.data[14] =
                    GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_TOP)
                        + 8
            );
        } else {
            crate::gl!(task.data[10] = 10);
            crate::gl!(
                task.data[11] =
                    GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_RIGHT)
                        - 8
            );
            crate::gl!(
                task.data[12] =
                    GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_BOTTOM)
                        - 8
            );
            crate::gl!(
                task.data[13] =
                    GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_RIGHT)
                        - 8
            );
            crate::gl!(
                task.data[14] =
                    GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_BOTTOM)
                        - 8
            );
        }
    }
    crate::gl!(task.data[1] = 6);
    crate::gl!(task.func = Some(AnimTask_SkillSwap_Step));
}
pub(crate) fn AnimTask_SkillSwap_Step(taskId: u8) {
    let mut spriteId: u8 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 6
            {
                crate::gl!(task.data[1] = 0);
                spriteId = CreateSprite(
                    crate::global::Rom::of(&*gSkillSwapOrbSpriteTemplate),
                    crate::gl!(task.data[11]),
                    crate::gl!(task.data[12]),
                    0,
                );
                if spriteId != MAX_SPRITES {
                    crate::gl!(gSprites[spriteId].data[0] = 16);
                    crate::gl!(gSprites[spriteId].data[2] = crate::gl!(task.data[13]));
                    crate::gl!(gSprites[spriteId].data[4] = crate::gl!(task.data[14]));
                    crate::gl!(gSprites[spriteId].data[5] = crate::gl!(task.data[10]));
                    InitAnimArcTranslation(crate::gl!(&gSprites[spriteId]));
                    StartSpriteAffineAnim(
                        crate::gl!(&gSprites[spriteId]),
                        crate::gl!(task.data[2]) as u8 & 3,
                    );
                }
                if ({
                    crate::gl!(task.data[2] += 1);
                    crate::gl!(task.data[2])
                }) == 12
                {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        1 if ({
            crate::gl!(task.data[1] += 1);
            crate::gl!(task.data[1])
        }) > 17 =>
        {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimSkillSwapOrb(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
        DestroySprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ExtrasensoryDistortion(taskId: u8) {
    let mut scanlineParams: ScanlineEffectParams = zeroed();
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let yOffset: u8 = GetBattlerYCoordWithElevation(gBattleAnimTarget.get());
    crate::gl!(task.data[14] = yOffset as i16 - 32);
    match crate::gl!(gBattleAnimArgs[0]) {
        0 => {
            crate::gl!(task.data[11] = 2);
            crate::gl!(task.data[12] = 5);
            crate::gl!(task.data[13] = 64);
            crate::gl!(task.data[15] = yOffset as i16 + 32);
        }
        1 => {
            crate::gl!(task.data[11] = 2);
            crate::gl!(task.data[12] = 5);
            crate::gl!(task.data[13] = 192);
            crate::gl!(task.data[15] = yOffset as i16 + 32);
        }
        2 => {
            crate::gl!(task.data[11] = 4);
            crate::gl!(task.data[12] = 4);
            crate::gl!(task.data[13] = 0);
            crate::gl!(task.data[15] = yOffset as i16 + 32);
        }
        _ => {}
    }
    if crate::gl!(task.data[14]) < 0 {
        crate::gl!(task.data[14] = 0);
    }
    if GetBattlerSpriteBGPriorityRank(gBattleAnimTarget.get()) == 1 {
        crate::gl!(task.data[10] = gBattle_BG1_X.get() as i16);
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000014);
    } else {
        crate::gl!(task.data[10] = gBattle_BG2_X.get() as i16);
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000018);
    }
    let mut i: i16 = crate::gl!(task.data[14]);
    while i as i32 <= crate::gl!(task.data[14]) as i32 + 64 {
        crate::gl!((crate::global::scanline_buffers())[0][i] = crate::gl!(task.data[10]) as u16);
        crate::gl!((crate::global::scanline_buffers())[1][i] = crate::gl!(task.data[10]) as u16);
        i += 1;
    }
    scanlineParams.dmaControl = 0xa2600001;
    scanlineParams.initState = 1;
    scanlineParams.unused9 = 0;
    ScanlineEffect_SetParams(scanlineParams);
    crate::gl!(task.func = Some(AnimTask_ExtrasensoryDistortion_Step));
}
pub(crate) fn AnimTask_ExtrasensoryDistortion_Step(taskId: u8) {
    let mut sineIndex: i16 = 0;
    let mut i: i16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            sineIndex = crate::gl!(task.data[13]);
            i = crate::gl!(task.data[14]);
            while i <= crate::gl!(task.data[15]) {
                let mut var2: i16 = shr_i32(
                    (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[sineIndex]
                        as i32,
                    crate::gl!(task.data[12]) as u32,
                ) as i16;
                if var2 > 0 {
                    var2 += crate::gl!(task.data[1]) & 3;
                } else if var2 < 0 {
                    var2 -= crate::gl!(task.data[1]) & 3;
                }
                crate::gl!(
                    (crate::global::scanline_buffers())[0][i] =
                        crate::gl!(task.data[10]) as u16 + var2 as u16
                );
                crate::gl!(
                    (crate::global::scanline_buffers())[1][i] =
                        crate::gl!(task.data[10]) as u16 + var2 as u16
                );
                sineIndex += crate::gl!(task.data[11]);
                i += 1;
            }
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 23
            {
                crate::gl!(task.data[0] += 1);
            }
        }
        1 => {
            crate::gl!(@at crate::scanline_effect::gScanlineEffect;.state = 3);
            crate::gl!(task.data[0] += 1);
        }
        2 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_TransparentCloneGrowAndShrink(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let matrixNum: i16 = AllocOamMatrix() as i16;
    if matrixNum == 0xFF {
        DestroyAnimVisualTask(taskId);
        return;
    }
    let spriteId: i16 = CloneBattlerSpriteWithBlend(crate::gl!(gBattleAnimArgs[0]) as u8);
    if spriteId < 0 {
        FreeOamMatrix(matrixNum as u8);
        DestroyAnimVisualTask(taskId);
        return;
    }
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
    crate::gl!(gSprites[spriteId].oam.set_matrixNum(matrixNum as u32));
    crate::gl!(gSprites[spriteId].set_affineAnimPaused(1));
    crate::gl!(gSprites[spriteId].subpriority += 1);
    SetSpriteRotScale(spriteId as u8, 256, 256, 0);
    CalcCenterToCornerVec(
        crate::gl!(&gSprites[spriteId]),
        crate::gl!(gSprites[spriteId].oam.shape()) as u8,
        crate::gl!(gSprites[spriteId].oam.size()) as u8,
        crate::gl!(gSprites[spriteId].oam.affineMode()) as u8,
    );
    crate::gl!(task.data[13] = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16);
    crate::gl!(task.data[14] = matrixNum);
    crate::gl!(task.data[15] = spriteId);
    crate::gl!(task.func = Some(AnimTask_TransparentCloneGrowAndShrink_Step));
}
pub(crate) fn AnimTask_TransparentCloneGrowAndShrink_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[1] += 4);
            crate::gl!(
                task.data[2] = 256
                    - ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [crate::gl!(task.data[1])]
                        >> 1)
            );
            SetSpriteRotScale(
                crate::gl!(task.data[15]) as u8,
                crate::gl!(task.data[2]),
                crate::gl!(task.data[2]),
                0,
            );
            SetBattlerSpriteYOffsetFromOtherYScale(
                crate::gl!(task.data[15]) as u8,
                crate::gl!(task.data[13]) as u8,
            );
            if crate::gl!(task.data[1]) == 48 {
                crate::gl!(task.data[0] += 1);
            }
        }
        1 => {
            crate::gl!(task.data[1] -= 4);
            crate::gl!(
                task.data[2] = 256
                    - ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [crate::gl!(task.data[1])]
                        >> 1)
            );
            SetSpriteRotScale(
                crate::gl!(task.data[15]) as u8,
                crate::gl!(task.data[2]),
                crate::gl!(task.data[2]),
                0,
            );
            SetBattlerSpriteYOffsetFromOtherYScale(
                crate::gl!(task.data[15]) as u8,
                crate::gl!(task.data[13]) as u8,
            );
            if crate::gl!(task.data[1]) == 0 {
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            DestroySpriteWithActiveSheet({
                let gl_i3 = crate::gl!(task.data[15]);
                crate::gl!(&gSprites[gl_i3])
            });
            crate::gl!(task.data[0] += 1);
        }
        3 => {
            FreeOamMatrix(crate::gl!(task.data[14]) as u8);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimPsychoBoost(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(
                sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
            );
            crate::gl!(
                sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
            );
            if IsContest() != 0 {
                crate::gl!(sprite.y += 12);
            }
            crate::gl!(sprite.data[1] = 8);
            SetGpuReg(REG_OFFSET_BLDCNT, 16192);
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (16 - crate::gl!(sprite.data[1]) as u16) << 8 | crate::gl!(sprite.data[1]) as u16,
            );
            crate::gl!(sprite.data[0] += 1);
        }
        1 => {
            if crate::gl!(sprite.affineAnimEnded()) != 0 {
                PlaySE12WithPanning(SE_M_TELEPORT, BattleAnimAdjustPanning(SOUND_PAN_ATTACKER));
                ChangeSpriteAffineAnim(sprite, 1);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            if ({
                let t1 = crate::gl!(sprite.data[2]);
                crate::gl!(sprite.data[2] += 1);
                t1
            }) > 1
            {
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.data[1] -= 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - crate::gl!(sprite.data[1]) as u16) << 8
                        | crate::gl!(sprite.data[1]) as u16,
                );
                if crate::gl!(sprite.data[1]) == 0 {
                    crate::gl!(sprite.data[0] += 1);
                    crate::gl!(sprite.set_invisible(TRUE as u16));
                }
            }
            crate::gl!(sprite.data[3] += 0x380);
            crate::gl!(sprite.y2 -= crate::gl!(sprite.data[3]) >> 8);
            crate::gl!(sprite.data[3] &= 0xFF);
        }
        3 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            DestroyAnimSprite(sprite);
        }
        _ => {}
    }
}
