//! Translated from `src/battle_anim_electric.c` by tools/rustport/c2rs.py.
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
    unused_assignments
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    BattleAnimAdjustPanning, DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible,
    IsContest, gAnimVisualTaskCount, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_flying::DestroyAnimSpriteAfterTimer;
use crate::battle_anim_mons::{
    AnimTranslateLinear, DestroySpriteAndMatrix, GetAnimBattlerSpriteId, GetBattlerSide,
    GetBattlerSpriteBGPriority, GetBattlerSpriteCoord, GetBattlerSpriteSubpriority,
    InitAnimLinearTranslation, InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget,
    RunStoredCallbackWhenAffineAnimEnds, RunStoredCallbackWhenAnimEnds, StoreSpriteCallbackInData6,
    TranslateSpriteInCircle, WaitAnimForDuration,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::sound::PlaySE12WithPanning;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeOamMatrix;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sAnim_Lightning sAnims_Lightning gLightningSpriteTemplate sAffineAnim_UnusedSpinningFist sAffineAnims_UnusedSpinningFist sUnusedSpinningFistSpriteTemplate sAnim_UnusedCirclingShock sAnims_UnusedCirclingShock sUnusedCirclingShockSpriteTemplate gSparkElectricitySpriteTemplate gZapCannonBallSpriteTemplate sAffineAnim_FlashingSpark sAffineAnims_FlashingSpark gZapCannonSparkSpriteTemplate sAnim_ThunderboltOrb sAnims_ThunderboltOrb sAffineAnim_ThunderboltOrb sAffineAnims_ThunderboltOrb gThunderboltOrbSpriteTemplate gSparkElectricityFlashingSpriteTemplate gElectricitySpriteTemplate gElectricBoltSegmentSpriteTemplate gThunderWaveSpriteTemplate sElectricChargingParticleCoordOffsets sAnim_ElectricChargingParticles_0 sAnim_ElectricChargingParticles_1 sAnims_ElectricChargingParticles gElectricChargingParticlesSpriteTemplate sAffineAnim_GrowingElectricOrb_0 sAffineAnim_GrowingElectricOrb_1 sAffineAnim_GrowingElectricOrb_2 sAffineAnims_GrowingElectricOrb gGrowingChargeOrbSpriteTemplate sAnim_ElectricPuff sAnims_ElectricPuff gElectricPuffSpriteTemplate gVoltTackleOrbSlideSpriteTemplate sAnim_VoltTackleBolt_0 sAnim_VoltTackleBolt_1 sAnim_VoltTackleBolt_2 sAnim_VoltTackleBolt_3 sAnims_VoltTackleBolt sAffineAnim_VoltTackleBolt sAffineAnims_VoltTackleBolt gVoltTackleBoltSpriteTemplate gGrowingShockWaveOrbSpriteTemplate gShockWaveProgressingBoltSpriteTemplate

static gElectricBoltSegmentSpriteTemplate: Table<SpriteTemplate> = Table(
    (&raw const crate::data::battle_anim_electric::gElectricBoltSegmentSpriteTemplate).cast(),
);
static gElectricChargingParticlesSpriteTemplate: Table<SpriteTemplate> = Table(
    (&raw const crate::data::battle_anim_electric::gElectricChargingParticlesSpriteTemplate).cast(),
);
static gLightningSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_electric::gLightningSpriteTemplate).cast());
static gShockWaveProgressingBoltSpriteTemplate: Table<SpriteTemplate> = Table(
    (&raw const crate::data::battle_anim_electric::gShockWaveProgressingBoltSpriteTemplate).cast(),
);
static gThunderWaveSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_electric::gThunderWaveSpriteTemplate).cast());
static gVoltTackleBoltSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_electric::gVoltTackleBoltSpriteTemplate).cast());
static sElectricChargingParticleCoordOffsets: Table<CArray<CArray<i8, 2>, 16>> = Table(
    (&raw const crate::data::battle_anim_electric::sElectricChargingParticleCoordOffsets).cast(),
);

pub(crate) fn AnimLightning(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.callback = Some(AnimLightning_Step));
}
pub(crate) fn AnimLightning_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimUnusedSpinningFist(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(sprite.callback = Some(AnimUnusedSpinningFist_Step));
}
pub(crate) fn AnimUnusedSpinningFist_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        DestroySpriteAndMatrix(sprite);
    }
}
pub(crate) fn AnimUnusedCirclingShock(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16);
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y -= crate::gl!(gBattleAnimArgs[1]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    }
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[4]));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(TranslateSpriteInCircle));
}
pub(crate) fn AnimSparkElectricity(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    let mut matrixNum: u32 = 0;
    match crate::gl!(gBattleAnimArgs[4]) {
        0 => {
            battler = gBattleAnimAttacker.get();
        }
        2 => {
            if IsBattlerSpriteVisible(gBattleAnimAttacker.get() ^ 2) == 0 {
                battler = gBattleAnimAttacker.get();
            } else {
                battler = gBattleAnimAttacker.get() ^ 2;
            }
        }
        3 if IsBattlerSpriteVisible(gBattleAnimAttacker.get() ^ 2) != 0 => {
            battler = gBattleAnimTarget.get() ^ 2;
        }
        _ => {
            battler = gBattleAnimTarget.get();
        }
    }
    if crate::gl!(gBattleAnimArgs[5]) == 0 {
        crate::gl!(sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X) as i16);
        crate::gl!(sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as i16);
    } else {
        crate::gl!(sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16);
        crate::gl!(sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16);
    }
    crate::gl!(
        sprite.x2 = (((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(gBattleAnimArgs[0])] as i32
            * crate::gl!(gBattleAnimArgs[1]) as i32)
            >> 8) as i16
    );
    crate::gl!(
        sprite.y2 = (((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(gBattleAnimArgs[0]) as i32 + 64] as i32
            * crate::gl!(gBattleAnimArgs[1]) as i32)
            >> 8) as i16
    );
    if crate::gl!(gBattleAnimArgs[6]) as i32 & 1 != 0 {
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(battler) as u16 + 1)
        );
    }
    matrixNum = crate::gl!(sprite.oam.matrixNum());
    let sineVal: i16 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
        [crate::gl!(gBattleAnimArgs[2])];
    crate::gl!(
        (crate::global::oam_matrices())[matrixNum].a = {
            crate::gl!(
                (crate::global::oam_matrices())[matrixNum].d =
                    (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [crate::gl!(gBattleAnimArgs[2]) as i32 + 64]
            );
            crate::gl!((crate::global::oam_matrices())[matrixNum].d)
        }
    );
    crate::gl!((crate::global::oam_matrices())[matrixNum].b = sineVal);
    crate::gl!((crate::global::oam_matrices())[matrixNum].c = -sineVal);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(DestroyAnimSpriteAfterTimer));
}
pub(crate) fn AnimZapCannonSpark(sprite: crate::global::Ref<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[6] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.oam.set_tileNum(
            crate::gl!(sprite.oam.tileNum()) + crate::gl!(gBattleAnimArgs[6]) as u16 * 4
        )
    );
    crate::gl!(sprite.callback = Some(AnimZapCannonSpark_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimZapCannonSpark_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) == 0 {
        crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[5])));
        crate::gl!(sprite.y2 += Cos(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[5])));
        crate::gl!(
            sprite.data[7] = (crate::gl!(sprite.data[7]) + crate::gl!(sprite.data[6])) & 0xFF
        );
        if crate::gl!(sprite.data[7]) % 3 == 0 {
            crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        }
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimThunderboltOrb_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[5] -= 1);
        crate::gl!(sprite.data[5])
    }) == -1
    {
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        crate::gl!(sprite.data[5] = crate::gl!(sprite.data[4]));
    }
    if ({
        let t2 = crate::gl!(sprite.data[3]);
        crate::gl!(sprite.data[3] -= 1);
        t2
    }) <= 0
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimThunderboltOrb(sprite: &crate::global::Global<Sprite>) {
    if IsContest() != 0 || GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[1])
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(AnimThunderboltOrb_Step));
}
pub(crate) fn AnimSparkElectricityFlashing(sprite: crate::global::Ref<Sprite>) {
    let mut battler: u8 = 0;
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    if crate::gl!(gBattleAnimArgs[7]) as i32 & 0x8000 != 0 {
        battler = gBattleAnimTarget.get();
    } else {
        battler = gBattleAnimAttacker.get();
    }
    if IsContest() != 0 || GetBattlerSide(battler) == B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[0])
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16
            + crate::gl!(gBattleAnimArgs[1])
    );
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[7]) & 0x7FFF);
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[6] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.oam.set_tileNum(
            crate::gl!(sprite.oam.tileNum()) + crate::gl!(gBattleAnimArgs[6]) as u16 * 4
        )
    );
    crate::gl!(sprite.callback = Some(AnimSparkElectricityFlashing_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimSparkElectricityFlashing_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[5])));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[5])));
    crate::gl!(sprite.data[7] = (crate::gl!(sprite.data[7]) + crate::gl!(sprite.data[6])) & 0xFF);
    if rem_i32(
        crate::gl!(sprite.data[7]) as i32,
        crate::gl!(sprite.data[4]) as i32,
    ) == 0
    {
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ TRUE as u16));
    }
    if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] -= 1);
        t1
    }) <= 0
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimElectricity(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimTarget(sprite, FALSE);
    crate::gl!(
        sprite.oam.set_tileNum(
            crate::gl!(sprite.oam.tileNum()) + crate::gl!(gBattleAnimArgs[3]) as u16 * 4
        )
    );
    if crate::gl!(gBattleAnimArgs[3]) == 1 {
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
    } else if crate::gl!(gBattleAnimArgs[3]) == 2 {
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_VFLIP));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
#[unsafe(no_mangle)]
pub fn AnimTask_ElectricBolt(taskId: u8) {
    task_set(
        taskId,
        0,
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
            + crate::gl!(gBattleAnimArgs[0]),
    );
    task_set(
        taskId,
        1,
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
            + crate::gl!(gBattleAnimArgs[1]),
    );
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[2]));
    task_set_func(taskId, Some(AnimTask_ElectricBolt_Step));
}
pub(crate) fn AnimTask_ElectricBolt_Step(taskId: u8) {
    let mut r8: u16 = 0;
    let mut r2: u16 = 0;
    let mut r12: i16 = 0;
    let mut spriteId: u8 = 0;
    let mut r7: u8 = 0;
    let sp: u8 = task_get(taskId, 2) as u8;
    let x: i16 = task_get(taskId, 0);
    let y: i16 = task_get(taskId, 1);
    if task_get(taskId, 2) == 0 {
        r8 = 0;
        r2 = 1;
        r12 = 16;
    } else {
        r12 = 16;
        r8 = 8;
        r2 = 4;
    }
    match task_get(taskId, 10) {
        0 => {
            r12 *= 1;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*gElectricBoltSegmentSpriteTemplate),
                x,
                y + r12,
                2,
            );
            r7 += 1;
        }
        2 => {
            r12 *= 2;
            r8 += r2;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*gElectricBoltSegmentSpriteTemplate),
                x,
                y + r12,
                2,
            );
            r7 += 1;
        }
        4 => {
            r12 *= 3;
            r8 += r2 * 2;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*gElectricBoltSegmentSpriteTemplate),
                x,
                y + r12,
                2,
            );
            r7 += 1;
        }
        6 => {
            r12 *= 4;
            r8 += r2 * 3;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*gElectricBoltSegmentSpriteTemplate),
                x,
                y + r12,
                2,
            );
            r7 += 1;
        }
        8 => {
            r12 *= 5;
            spriteId = CreateSprite(
                crate::global::Rom::of(&*gElectricBoltSegmentSpriteTemplate),
                x,
                y + r12,
                2,
            );
            r7 += 1;
        }
        10 => {
            DestroyAnimVisualTask(taskId);
            return;
        }
        _ => {}
    }
    if r7 != 0 {
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_tileNum(crate::gl!(gSprites[spriteId].oam.tileNum()) + r8)
        );
        crate::gl!(gSprites[spriteId].data[0] = sp as i16);
        crate::gl!(gSprites[spriteId].callback).unwrap_or_else(|| crate::c::missing())(crate::gl!(
            &gSprites[spriteId]
        ));
    }
    task_set(taskId, 10, task_get(taskId, 10) + 1);
}
pub(crate) fn AnimElectricBoltSegment(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.oam.set_shape(2));
        crate::gl!(sprite.oam.set_size(0));
    } else {
        crate::gl!(sprite.oam.set_shape(0));
        crate::gl!(sprite.oam.set_size(1));
    }
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) == 15
    {
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimThunderWave(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*gThunderWaveSpriteTemplate),
        crate::gl!(sprite.x) + 32,
        crate::gl!(sprite.y),
        crate::gl!(sprite.subpriority),
    );
    crate::gl!(
        gSprites[spriteId]
            .oam
            .set_tileNum(crate::gl!(gSprites[spriteId].oam.tileNum()) + 8)
    );
    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() + (1));
    crate::gl!(gSprites[spriteId].callback = Some(AnimThunderWave_Step));
    crate::gl!(sprite.callback = Some(AnimThunderWave_Step));
}
pub(crate) fn AnimThunderWave_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 3
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    }
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) == 51
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ElectricChargingParticles(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            task.data[14] =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            task.data[15] =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
    } else {
        crate::gl!(
            task.data[14] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            task.data[15] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
    }
    crate::gl!(task.data[6] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(task.data[7] = 0);
    crate::gl!(task.data[8] = 0);
    crate::gl!(task.data[9] = 0);
    crate::gl!(task.data[10] = 0);
    crate::gl!(task.data[11] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(task.data[12] = 0);
    crate::gl!(task.data[13] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(task.func = Some(AnimTask_ElectricChargingParticles_Step));
}
pub(crate) fn AnimTask_ElectricChargingParticles_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[6]) != 0 {
        if ({
            crate::gl!(task.data[12] += 1);
            crate::gl!(task.data[12])
        }) > crate::gl!(task.data[13])
        {
            crate::gl!(task.data[12] = 0);
            let spriteId: u8 = CreateSprite(
                crate::global::Rom::of(&*gElectricChargingParticlesSpriteTemplate),
                crate::gl!(task.data[14]),
                crate::gl!(task.data[15]),
                2,
            );
            if spriteId != MAX_SPRITES {
                let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
                crate::gl!(
                    sprite.x +=
                        sElectricChargingParticleCoordOffsets[crate::gl!(task.data[9])][0] as i16
                );
                crate::gl!(
                    sprite.y +=
                        sElectricChargingParticleCoordOffsets[crate::gl!(task.data[9])][1] as i16
                );
                crate::gl!(sprite.data[0] = 40 - crate::gl!(task.data[8]) * 5);
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(sprite.data[2] = crate::gl!(task.data[14]));
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(sprite.data[4] = crate::gl!(task.data[15]));
                crate::gl!(sprite.data[5] = taskId as i16);
                InitAnimLinearTranslation(sprite);
                StoreSpriteCallbackInData6(sprite, Some(AnimElectricChargingParticles));
                crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
                if ({
                    crate::gl!(task.data[9] += 1);
                    crate::gl!(task.data[9])
                }) > 15
                {
                    crate::gl!(task.data[9] = 0);
                }
                if ({
                    crate::gl!(task.data[10] += 1);
                    crate::gl!(task.data[10])
                }) >= crate::gl!(task.data[11])
                {
                    crate::gl!(task.data[10] = 0);
                    if crate::gl!(task.data[8]) <= 5 {
                        crate::gl!(task.data[8] += 1);
                    }
                }
                crate::gl!(task.data[7] += 1);
                crate::gl!(task.data[6] -= 1);
            }
        }
    } else if crate::gl!(task.data[7]) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimElectricChargingParticles_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        task_set(
            crate::gl!(sprite.data[5]),
            7,
            task_get(crate::gl!(sprite.data[5]), 7) - 1,
        );
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimElectricChargingParticles(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAnim(sprite, 1);
    crate::gl!(sprite.callback = Some(AnimElectricChargingParticles_Step));
}
pub(crate) fn AnimGrowingChargeOrb(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
    }
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
}
pub(crate) fn AnimElectricPuff(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
    }
    crate::gl!(sprite.x2 = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.y2 = crate::gl!(gBattleAnimArgs[2]));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
}
pub(crate) fn AnimVoltTackleOrbSlide(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAffineAnim(sprite, 1);
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[6] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    crate::gl!(sprite.data[7] = 16);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
        crate::gl!(sprite.data[7] *= -1);
    }
    crate::gl!(sprite.callback = Some(AnimVoltTackleOrbSlide_Step));
}
pub(crate) fn AnimVoltTackleOrbSlide_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 40
            {
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 => {
            crate::gl!(sprite.x += crate::gl!(sprite.data[7]));
            {
                let gl_i0 = crate::gl!(sprite.data[6]);
                crate::gl!(gSprites[gl_i0].x2 += crate::gl!(sprite.data[7]))
            };
            if crate::gl!(sprite.x) as u16 as i32 + 80 > 400 {
                DestroySpriteAndMatrix(sprite);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_VoltTackleAttackerReappear(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[15] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
            crate::gl!(
                task.data[14] =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            );
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(task.data[14] = -32);
                crate::gl!(task.data[13] = 2);
            } else {
                crate::gl!(task.data[14] = 32);
                crate::gl!(task.data[13] = -2);
            }
            {
                let gl_i1 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i1].x2 = crate::gl!(task.data[14]))
            };
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 1
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(gSprites[crate::gl!(task.data[15])].set_invisible(
                    crate::gl!(gSprites[crate::gl!(task.data[15])].invisible()) ^ 1
                ));
                if crate::gl!(task.data[14]) != 0 {
                    crate::gl!(task.data[14] += crate::gl!(task.data[13]));
                    {
                        let gl_i2 = crate::gl!(task.data[15]);
                        crate::gl!(gSprites[gl_i2].x2 = crate::gl!(task.data[14]))
                    };
                } else {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        2 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 1
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(gSprites[crate::gl!(task.data[15])].set_invisible(
                    crate::gl!(gSprites[crate::gl!(task.data[15])].invisible()) ^ 1
                ));
                if ({
                    crate::gl!(task.data[2] += 1);
                    crate::gl!(task.data[2])
                }) == 8
                {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        3 => {
            crate::gl!(gSprites[crate::gl!(task.data[15])].set_invisible(FALSE as u16));
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_VoltTackleBolt(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(
                task.data[1] = (if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                    1
                } else {
                    -1
                }) as i16
            );
            match crate::gl!(gBattleAnimArgs[0]) {
                0 => {
                    crate::gl!(
                        task.data[3] =
                            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2)
                                as i16
                    );
                    crate::gl!(
                        task.data[5] = GetBattlerSpriteCoord(
                            gBattleAnimAttacker.get(),
                            BATTLER_COORD_Y_PIC_OFFSET,
                        ) as i16
                    );
                    crate::gl!(task.data[4] = crate::gl!(task.data[1]) * 128 + 120);
                }
                4 => {
                    crate::gl!(task.data[3] = 120 - crate::gl!(task.data[1]) * 128);
                    crate::gl!(
                        task.data[5] = GetBattlerSpriteCoord(
                            gBattleAnimTarget.get(),
                            BATTLER_COORD_Y_PIC_OFFSET
                        ) as i16
                    );
                    crate::gl!(
                        task.data[4] =
                            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2)
                                as i16
                                - crate::gl!(task.data[1]) * 32
                    );
                }
                _ => {
                    if crate::gl!(gBattleAnimArgs[0]) as i32 & 1 != 0 {
                        crate::gl!(task.data[3] = 256);
                        crate::gl!(task.data[4] = -16);
                    } else {
                        crate::gl!(task.data[3] = -16);
                        crate::gl!(task.data[4] = 256);
                    }
                    if crate::gl!(task.data[1]) == 1 {
                        crate::gl!(task.data[5] = 80 - crate::gl!(gBattleAnimArgs[0]) * 10);
                    } else {
                        crate::gl!(task.data[5] = crate::gl!(gBattleAnimArgs[0]) * 10 + 40);
                        let temp: u16 = crate::gl!(task.data[3]) as u16;
                        crate::gl!(task.data[3] = crate::gl!(task.data[4]));
                        crate::gl!(task.data[4] = temp as i16);
                    }
                }
            }
            if crate::gl!(task.data[3]) < crate::gl!(task.data[4]) {
                crate::gl!(task.data[1] = 1);
                crate::gl!(task.data[6] = 0);
            } else {
                crate::gl!(task.data[1] = -1);
                crate::gl!(task.data[6] = 3);
            }
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            if ({
                crate::gl!(task.data[2] += 1);
                crate::gl!(task.data[2])
            }) > 0
            {
                crate::gl!(task.data[2] = 0);
                if CreateVoltTackleBolt(task, taskId) != 0
                    || CreateVoltTackleBolt(task, taskId) != 0
                {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        2 if crate::gl!(task.data[7]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn CreateVoltTackleBolt(task: &crate::global::Global<Task>, taskId: u8) -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*gVoltTackleBoltSpriteTemplate),
        crate::gl!(task.data[3]),
        crate::gl!(task.data[5]),
        35,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].data[6] = taskId as i16);
        crate::gl!(gSprites[spriteId].data[7] = 7);
        crate::gl!(task.data[7] += 1);
    }
    crate::gl!(task.data[6] += crate::gl!(task.data[1]));
    if crate::gl!(task.data[6]) < 0 {
        crate::gl!(task.data[6] = 3);
    }
    if crate::gl!(task.data[6]) > 3 {
        crate::gl!(task.data[6] = 0);
    }
    crate::gl!(task.data[3] += crate::gl!(task.data[1]) * 16);
    if crate::gl!(task.data[1]) == 1 && crate::gl!(task.data[3]) >= crate::gl!(task.data[4])
        || crate::gl!(task.data[1]) == -1 && crate::gl!(task.data[3]) <= crate::gl!(task.data[4])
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
pub(crate) fn AnimVoltTackleBolt(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 12
    {
        task_set(
            crate::gl!(sprite.data[6]),
            crate::gl!(sprite.data[7]),
            task_get(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])) - 1,
        );
        FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimGrowingShockWaveOrb(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(
                sprite.x =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            );
            crate::gl!(
                sprite.y =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                        as i16
            );
            StartSpriteAffineAnim(sprite, 2);
            crate::gl!(sprite.data[0] += 1);
        }
        1 if crate::gl!(sprite.affineAnimEnded()) != 0 => {
            DestroySpriteAndMatrix(sprite);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShockWaveProgressingBolt(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(
                task.data[6] =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            );
            crate::gl!(
                task.data[7] =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                        as i16
            );
            crate::gl!(task.data[8] = 4);
            crate::gl!(
                task.data[10] =
                    GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            );
            crate::gl!(
                task.data[9] = ((crate::gl!(task.data[10]) as i32
                    - crate::gl!(task.data[6]) as i32)
                    / 5) as i16
            );
            crate::gl!(task.data[4] = 7);
            crate::gl!(task.data[5] = -1);
            crate::gl!(task.data[11] = 12);
            crate::gl!(task.data[12] = BattleAnimAdjustPanning(SOUND_PAN_ATTACKER) as i16);
            crate::gl!(task.data[13] = BattleAnimAdjustPanning(SOUND_PAN_TARGET) as i16);
            crate::gl!(task.data[14] = crate::gl!(task.data[12]));
            crate::gl!(
                task.data[15] = ((crate::gl!(task.data[13]) as i32
                    - crate::gl!(task.data[12]) as i32)
                    / 3) as i16
            );
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 0
            {
                crate::gl!(task.data[1] = 0);
                if CreateShockWaveBoltSprite(task, taskId) != 0 {
                    if crate::gl!(task.data[2]) == 5 {
                        crate::gl!(task.data[0] = 3);
                    } else {
                        crate::gl!(task.data[0] += 1);
                    }
                }
            }
            if crate::gl!(task.data[11]) != 0 {
                crate::gl!(task.data[11] -= 1);
            }
        }
        2 => {
            if crate::gl!(task.data[11]) != 0 {
                crate::gl!(task.data[11] -= 1);
            }
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 4
            {
                crate::gl!(task.data[1] = 0);
                if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                    crate::gl!(task.data[7] = 4);
                    crate::gl!(task.data[8] = 68);
                    crate::gl!(task.data[4] = 0);
                    crate::gl!(task.data[5] = 1);
                } else {
                    crate::gl!(task.data[7] = 68);
                    crate::gl!(task.data[8] = 4);
                    crate::gl!(task.data[4] = 7);
                    crate::gl!(task.data[5] = -1);
                }
                if crate::gl!(task.data[11]) != 0 {
                    crate::gl!(task.data[0] = 4);
                } else {
                    crate::gl!(task.data[0] = 1);
                }
            }
        }
        3 => {
            if crate::gl!(task.data[3]) == 0 {
                DestroyAnimVisualTask(taskId);
            }
        }
        4 => {
            if crate::gl!(task.data[11]) != 0 {
                crate::gl!(task.data[11] -= 1);
            } else {
                crate::gl!(task.data[0] = 1);
            }
        }
        _ => {}
    }
}
fn CreateShockWaveBoltSprite(task: &crate::global::Global<Task>, taskId: u8) -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*gShockWaveProgressingBoltSpriteTemplate),
        crate::gl!(task.data[6]),
        crate::gl!(task.data[7]),
        35,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].oam.set_tileNum(
            crate::gl!(gSprites[spriteId].oam.tileNum()) + crate::gl!(task.data[4]) as u16
        ));
        crate::gl!(task.data[4] += crate::gl!(task.data[5]));
        if crate::gl!(task.data[4]) < 0 {
            crate::gl!(task.data[4] = 7);
        }
        if crate::gl!(task.data[4]) > 7 {
            crate::gl!(task.data[4] = 0);
        }
        crate::gl!(gSprites[spriteId].data[6] = taskId as i16);
        crate::gl!(gSprites[spriteId].data[7] = 3);
        crate::gl!(task.data[3] += 1);
    }
    if crate::gl!(task.data[4]) == 0 && crate::gl!(task.data[5]) > 0 {
        crate::gl!(task.data[14] += crate::gl!(task.data[15]));
        PlaySE12WithPanning(SE_M_THUNDERBOLT, crate::gl!(task.data[14]) as i8);
    }
    if crate::gl!(task.data[5]) < 0 && crate::gl!(task.data[7]) <= crate::gl!(task.data[8])
        || crate::gl!(task.data[5]) > 0 && crate::gl!(task.data[7]) >= crate::gl!(task.data[8])
    {
        crate::gl!(task.data[2] += 1);
        crate::gl!(task.data[6] += crate::gl!(task.data[9]));
        return TRUE;
    } else {
        crate::gl!(task.data[7] += crate::gl!(task.data[5]) * 8);
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn AnimShockWaveProgressingBolt(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 12
    {
        task_set(
            crate::gl!(sprite.data[6]),
            crate::gl!(sprite.data[7]),
            task_get(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])) - 1,
        );
        DestroySprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShockWaveLightning(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(
                task.data[15] =
                    GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16 + 32
            );
            crate::gl!(task.data[14] = crate::gl!(task.data[15]));
            while crate::gl!(task.data[14]) > 16 {
                crate::gl!(task.data[14] -= 32);
            }
            crate::gl!(
                task.data[13] =
                    GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            );
            crate::gl!(
                task.data[12] = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) as i16 - 2
            );
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 1
            {
                crate::gl!(task.data[1] = 0);
                if CreateShockWaveLightningSprite(task, taskId) != 0 {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        2 if crate::gl!(task.data[10]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn CreateShockWaveLightningSprite(task: &crate::global::Global<Task>, taskId: u8) -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*gLightningSpriteTemplate),
        crate::gl!(task.data[13]),
        crate::gl!(task.data[14]),
        crate::gl!(task.data[12]) as u8,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].callback = Some(AnimShockWaveLightning));
        crate::gl!(gSprites[spriteId].data[6] = taskId as i16);
        crate::gl!(gSprites[spriteId].data[7] = 10);
        crate::gl!(task.data[10] += 1);
    }
    if crate::gl!(task.data[14]) >= crate::gl!(task.data[15]) {
        return TRUE;
    }
    crate::gl!(task.data[14] += 32);
    FALSE
}
pub(crate) fn AnimShockWaveLightning(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        task_set(
            crate::gl!(sprite.data[6]),
            crate::gl!(sprite.data[7]),
            task_get(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])) - 1,
        );
        DestroySprite(sprite);
    }
}
