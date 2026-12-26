//! Translated from `src/battle_transition_frontier.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity
)]

use crate::battle_transition::GetBg0TilesDst;
use crate::bg::{ChangeBgX, ChangeBgY};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::{ClearGpuRegBits, SetGpuReg, SetGpuRegBits};
use crate::palette::{BeginNormalPaletteFade, LoadPalette, gPaletteFade};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::task::DestroyTask;
use crate::task::{gTasks, task_get};
use crate::trig::{Cos2, Sin2};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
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
const sTargetX: usize = 0;
const tState: usize = 0;
const sTargetY: usize = 1;
const tTimer: usize = 1;
const sAngle: usize = 2;
const sSpeedX: usize = 2;
const tBlend: usize = 2;
const sRotateSpeed: usize = 3;
const sSpeedY: usize = 3;
const tFadeTimer: usize = 3;
const sRadius: usize = 4;
const sTimerX: usize = 4;
const tCircle1SpriteId: usize = 4;
const sTargetRadius: usize = 5;
const sTimerY: usize = 5;
const tCircle2SpriteId: usize = 5;
const sDelayX: usize = 6;
const sRadiusDelta: usize = 6;
const tCircle3SpriteId: usize = 6;
const sDelayY: usize = 7;
// Data tables (translate with cdata.py): sLogoCenter_Gfx sLogoCenter_Tilemap sLogoCircles_Gfx sLogo_Pal sFiller sOamData_LogoCircles sSpriteSheet_LogoCircles sSpritePalette_LogoCircles sAnim_LogoCircle_Top sAnim_LogoCircle_Left sAnim_LogoCircle_Right sAnimTable_LogoCircles sSpriteTemplate_LogoCircles sFrontierCirclesMeet_Funcs sFrontierCirclesCross_Funcs sFrontierCirclesAsymmetricSpiral_Funcs sFrontierCirclesSymmetricSpiral_Funcs sFrontierCirclesMeetInSeq_Funcs sFrontierCirclesCrossInSeq_Funcs sFrontierCirclesAsymmetricSpiralInSeq_Funcs sFrontierCirclesSymmetricSpiralInSeq_Funcs

const PALTAG_LOGO_CIRCLES: u16 = 11920;

static sFrontierCirclesAsymmetricSpiralInSeq_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> = Table((&raw const crate::data::battle_transition_frontier::sFrontierCirclesAsymmetricSpiralInSeq_Funcs).cast());
static sFrontierCirclesAsymmetricSpiral_Funcs: Table<
    CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>,
> = Table(
    (&raw const crate::data::battle_transition_frontier::sFrontierCirclesAsymmetricSpiral_Funcs)
        .cast(),
);
static sFrontierCirclesCrossInSeq_Funcs: Table<
    CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>,
> = Table(
    (&raw const crate::data::battle_transition_frontier::sFrontierCirclesCrossInSeq_Funcs).cast(),
);
static sFrontierCirclesCross_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> =
    Table((&raw const crate::data::battle_transition_frontier::sFrontierCirclesCross_Funcs).cast());
static sFrontierCirclesMeetInSeq_Funcs: Table<
    CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>,
> = Table(
    (&raw const crate::data::battle_transition_frontier::sFrontierCirclesMeetInSeq_Funcs).cast(),
);
static sFrontierCirclesMeet_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> =
    Table((&raw const crate::data::battle_transition_frontier::sFrontierCirclesMeet_Funcs).cast());
static sFrontierCirclesSymmetricSpiralInSeq_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> = Table((&raw const crate::data::battle_transition_frontier::sFrontierCirclesSymmetricSpiralInSeq_Funcs).cast());
static sFrontierCirclesSymmetricSpiral_Funcs: Table<
    CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>,
> = Table(
    (&raw const crate::data::battle_transition_frontier::sFrontierCirclesSymmetricSpiral_Funcs)
        .cast(),
);
static sLogoCenter_Gfx: Table<CArray<u32, 119>> =
    Table((&raw const crate::data::battle_transition_frontier::sLogoCenter_Gfx).cast());
static sLogoCenter_Tilemap: Table<CArray<u32, 107>> =
    Table((&raw const crate::data::battle_transition_frontier::sLogoCenter_Tilemap).cast());
static sLogo_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_transition_frontier::sLogo_Pal).cast());
static sSpritePalette_LogoCircles: Table<SpritePalette> =
    Table((&raw const crate::data::battle_transition_frontier::sSpritePalette_LogoCircles).cast());
static sSpriteSheet_LogoCircles: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::battle_transition_frontier::sSpriteSheet_LogoCircles).cast());
static sSpriteTemplate_LogoCircles: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_transition_frontier::sSpriteTemplate_LogoCircles).cast());

/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

fn LoadLogoGfx() {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LZ77UnCompVram(crate::global::Link::first(&sLogoCenter_Gfx), tileset.cast());
    LZ77UnCompVram(
        crate::global::Link::first(&sLogoCenter_Tilemap),
        tilemap.cast(),
    );
    LoadPalette(crate::global::Rom::of(&*sLogo_Pal).link().cast(), 240, 32);
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&*sSpriteSheet_LogoCircles)
            .link()
            .r(),
    );
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_LogoCircles).link());
}
fn CreateSlidingLogoCircleSprite(
    x: i16,
    y: i16,
    delayX: u8,
    delayY: u8,
    speedX: i8,
    speedY: i8,
    spriteAnimNum: u8,
) -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_LogoCircles),
        x,
        y,
        0,
    );
    match spriteAnimNum {
        0 => {
            {
                let gl_i0 = sTargetX;
                crate::gl!(gSprites[spriteId].data[gl_i0] = 120)
            };
            {
                let gl_i1 = sTargetY;
                crate::gl!(gSprites[spriteId].data[gl_i1] = 45)
            };
        }
        1 => {
            {
                let gl_i2 = sTargetX;
                crate::gl!(gSprites[spriteId].data[gl_i2] = 89)
            };
            {
                let gl_i3 = sTargetY;
                crate::gl!(gSprites[spriteId].data[gl_i3] = 97)
            };
        }
        2 => {
            {
                let gl_i4 = sTargetX;
                crate::gl!(gSprites[spriteId].data[gl_i4] = 151)
            };
            {
                let gl_i5 = sTargetY;
                crate::gl!(gSprites[spriteId].data[gl_i5] = 97)
            };
        }
        _ => {}
    }
    {
        let gl_i6 = sSpeedX;
        crate::gl!(gSprites[spriteId].data[gl_i6] = speedX as i16)
    };
    {
        let gl_i7 = sSpeedY;
        crate::gl!(gSprites[spriteId].data[gl_i7] = speedY as i16)
    };
    {
        let gl_i8 = sDelayX;
        crate::gl!(gSprites[spriteId].data[gl_i8] = delayX as i16)
    };
    {
        let gl_i9 = sDelayY;
        crate::gl!(gSprites[spriteId].data[gl_i9] = delayY as i16)
    };
    {
        let gl_i10 = sTimerX;
        crate::gl!(gSprites[spriteId].data[gl_i10] = 0)
    };
    {
        let gl_i11 = sTimerY;
        crate::gl!(gSprites[spriteId].data[gl_i11] = 0)
    };
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), spriteAnimNum);
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_LogoCircleSlide));
    spriteId
}
pub(crate) fn SpriteCB_LogoCircleSlide(sprite: &crate::global::Global<Sprite>) {
    let data: crate::global::Loan<'_, i16> = crate::global::Loan::to(crate::gl!(&sprite.data[0]));
    if crate::gl!(sprite.x) == *data && crate::gl!(sprite.y) == *data.at(1) {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    } else {
        if *data.at(4) == *data.at(6) {
            crate::gl!(sprite.x += *data.at(2));
            *data.at(4) = 0;
        } else {
            *data.at(4) += 1;
        }
        if *data.at(5) == *data.at(7) {
            crate::gl!(sprite.y += *data.at(3));
            *data.at(5) = 0;
        } else {
            *data.at(5) += 1;
        }
    }
}
fn CreateSpiralingLogoCircleSprite(
    x: i16,
    y: i16,
    angle: i16,
    rotateSpeed: i16,
    radiusStart: i16,
    radiusEnd: i16,
    radiusDelta: i16,
    spriteAnimNum: u8,
) -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_LogoCircles),
        x,
        y,
        0,
    );
    match spriteAnimNum {
        0 => {
            {
                let gl_i12 = sTargetX;
                crate::gl!(gSprites[spriteId].data[gl_i12] = 120)
            };
            {
                let gl_i13 = sTargetY;
                crate::gl!(gSprites[spriteId].data[gl_i13] = 45)
            };
        }
        1 => {
            {
                let gl_i14 = sTargetX;
                crate::gl!(gSprites[spriteId].data[gl_i14] = 89)
            };
            {
                let gl_i15 = sTargetY;
                crate::gl!(gSprites[spriteId].data[gl_i15] = 97)
            };
        }
        2 => {
            {
                let gl_i16 = sTargetX;
                crate::gl!(gSprites[spriteId].data[gl_i16] = 151)
            };
            {
                let gl_i17 = sTargetY;
                crate::gl!(gSprites[spriteId].data[gl_i17] = 97)
            };
        }
        _ => {}
    }
    {
        let gl_i18 = sAngle;
        crate::gl!(gSprites[spriteId].data[gl_i18] = angle)
    };
    {
        let gl_i19 = sRotateSpeed;
        crate::gl!(gSprites[spriteId].data[gl_i19] = rotateSpeed)
    };
    {
        let gl_i20 = sRadius;
        crate::gl!(gSprites[spriteId].data[gl_i20] = radiusStart)
    };
    {
        let gl_i21 = sTargetRadius;
        crate::gl!(gSprites[spriteId].data[gl_i21] = radiusEnd)
    };
    {
        let gl_i22 = sRadiusDelta;
        crate::gl!(gSprites[spriteId].data[gl_i22] = radiusDelta)
    };
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), spriteAnimNum);
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_LogoCircleSpiral));
    spriteId
}
pub(crate) fn SpriteCB_LogoCircleSpiral(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x2 = ((Sin2(crate::gl!(sprite.data[sAngle]) as u16) as i32
            * crate::gl!(sprite.data[sRadius]) as i32)
            >> 12) as i16
    );
    crate::gl!(
        sprite.y2 = ((Cos2(crate::gl!(sprite.data[sAngle]) as u16) as i32
            * crate::gl!(sprite.data[sRadius]) as i32)
            >> 12) as i16
    );
    crate::gl!(
        sprite.data[sAngle] = ((crate::gl!(sprite.data[sAngle]) as i32
            + crate::gl!(sprite.data[sRotateSpeed]) as i32)
            % 360) as i16
    );
    if crate::gl!(sprite.data[sRadius]) != crate::gl!(sprite.data[sTargetRadius]) {
        crate::gl!(sprite.data[sRadius] += crate::gl!(sprite.data[sRadiusDelta]));
    } else {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
fn DestroyLogoCirclesGfx(task: &crate::global::Global<Task>) {
    FreeSpriteTilesByTag(PALTAG_LOGO_CIRCLES);
    FreeSpritePaletteByTag(PALTAG_LOGO_CIRCLES);
    DestroySprite({
        let gl_i23 = crate::gl!(task.data[tCircle1SpriteId]);
        crate::gl!(&gSprites[gl_i23])
    });
    DestroySprite({
        let gl_i24 = crate::gl!(task.data[tCircle2SpriteId]);
        crate::gl!(&gSprites[gl_i24])
    });
    DestroySprite({
        let gl_i25 = crate::gl!(task.data[tCircle3SpriteId]);
        crate::gl!(&gSprites[gl_i25])
    });
}
fn IsLogoCirclesAnimFinished(task: &crate::global::Global<Task>) -> u8 {
    if ({
        let gl_i26 = crate::gl!(task.data[tCircle1SpriteId]);
        crate::gl!(gSprites[gl_i26].callback)
    }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
        && ({
            let gl_i27 = crate::gl!(task.data[tCircle2SpriteId]);
            crate::gl!(gSprites[gl_i27].callback)
        }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
        && ({
            let gl_i28 = crate::gl!(task.data[tCircle3SpriteId]);
            crate::gl!(gSprites[gl_i28].callback)
        }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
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
pub(crate) fn Circles_Init(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[tTimer]) == 0 {
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN1_ON);
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG0_ON);
        crate::gl!(task.data[tTimer] += 1);
        return FALSE;
    } else {
        LoadLogoGfx();
        SetGpuReg(REG_OFFSET_BLDCNT, 16193);
        SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
        ChangeBgX(0, 0, BG_COORD_SET);
        ChangeBgY(0, 0, BG_COORD_SET);
        ChangeBgY(0, 0x500, BG_COORD_SUB);
        crate::gl!(task.data[tTimer] = 0);
        crate::gl!(task.data[tState] += 1);
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn FadeInCenterLogoCircle(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[tBlend]) == 0 {
        SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG0_ON);
    }
    if crate::gl!(task.data[tBlend]) == 16 {
        if crate::gl!(task.data[tFadeTimer]) == 31 {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 0x10, 0);
            crate::gl!(task.data[tState] += 1);
        } else {
            crate::gl!(task.data[tFadeTimer] += 1);
        }
    } else {
        crate::gl!(task.data[tBlend] += 1);
        let blnd: u16 = crate::gl!(task.data[tBlend]) as u16;
        SetGpuReg(REG_OFFSET_BLDALPHA, (16 - blnd) << 8 | blnd);
    }
    FALSE
}
pub(crate) fn WaitForLogoCirclesAnim(task: &crate::global::Global<Task>) -> u8 {
    if IsLogoCirclesAnimFinished(task) == TRUE {
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub fn Task_FrontierCirclesMeet(taskId: u8) {
    while sFrontierCirclesMeet_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn CirclesMeet_CreateSprites(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(
        task.data[tCircle1SpriteId] = CreateSlidingLogoCircleSprite(120, -51, 0, 0, 0, 2, 0) as i16
    );
    crate::gl!(
        task.data[tCircle2SpriteId] = CreateSlidingLogoCircleSprite(-7, 193, 0, 0, 2, -2, 1) as i16
    );
    crate::gl!(
        task.data[tCircle3SpriteId] =
            CreateSlidingLogoCircleSprite(247, 193, 0, 0, -2, -2, 2) as i16
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn CirclesMeet_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyLogoCirclesGfx(task);
        DestroyTask(FindTaskIdByFunc(Some(Task_FrontierCirclesMeet)));
    }
    FALSE
}
pub fn Task_FrontierCirclesCross(taskId: u8) {
    while sFrontierCirclesCross_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn CirclesCross_CreateSprites(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(
        task.data[tCircle1SpriteId] =
            CreateSlidingLogoCircleSprite(120, 197, 0, 0, 0, -4, 0) as i16
    );
    crate::gl!(
        task.data[tCircle2SpriteId] = CreateSlidingLogoCircleSprite(241, 59, 0, 1, -4, 2, 1) as i16
    );
    crate::gl!(
        task.data[tCircle3SpriteId] = CreateSlidingLogoCircleSprite(-1, 59, 0, 1, 4, 2, 2) as i16
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn CirclesCross_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyLogoCirclesGfx(task);
        DestroyTask(FindTaskIdByFunc(Some(Task_FrontierCirclesCross)));
    }
    FALSE
}
pub fn Task_FrontierCirclesAsymmetricSpiral(taskId: u8) {
    while sFrontierCirclesAsymmetricSpiral_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn CirclesAsymmetricSpiral_CreateSprites(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(
        task.data[tCircle1SpriteId] =
            CreateSpiralingLogoCircleSprite(120, 45, 12, 4, 128, 0, -4, 0) as i16
    );
    crate::gl!(
        task.data[tCircle2SpriteId] =
            CreateSpiralingLogoCircleSprite(89, 97, 252, 4, 128, 0, -4, 1) as i16
    );
    crate::gl!(
        task.data[tCircle3SpriteId] =
            CreateSpiralingLogoCircleSprite(151, 97, 132, 4, 128, 0, -4, 2) as i16
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn CirclesAsymmetricSpiral_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyLogoCirclesGfx(task);
        DestroyTask(FindTaskIdByFunc(Some(Task_FrontierCirclesAsymmetricSpiral)));
    }
    FALSE
}
pub fn Task_FrontierCirclesSymmetricSpiral(taskId: u8) {
    while sFrontierCirclesSymmetricSpiral_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn CirclesSymmetricSpiral_CreateSprites(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(
        task.data[tCircle1SpriteId] =
            CreateSpiralingLogoCircleSprite(120, 80, 284, 8, 131, 35, -3, 0) as i16
    );
    crate::gl!(
        task.data[tCircle2SpriteId] =
            CreateSpiralingLogoCircleSprite(120, 80, 44, 8, 131, 35, -3, 1) as i16
    );
    crate::gl!(
        task.data[tCircle3SpriteId] =
            CreateSpiralingLogoCircleSprite(121, 80, 164, 8, 131, 35, -3, 2) as i16
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn CirclesSymmetricSpiral_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyLogoCirclesGfx(task);
        DestroyTask(FindTaskIdByFunc(Some(Task_FrontierCirclesSymmetricSpiral)));
    }
    FALSE
}
pub fn Task_FrontierCirclesMeetInSeq(taskId: u8) {
    while sFrontierCirclesMeetInSeq_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn CirclesMeetInSeq_CreateSprites(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[tTimer]) == 0 {
        crate::gl!(
            task.data[tCircle1SpriteId] =
                CreateSlidingLogoCircleSprite(120, -51, 0, 0, 0, 4, 0) as i16
        );
    } else if crate::gl!(task.data[tTimer]) == 16 {
        crate::gl!(
            task.data[tCircle2SpriteId] =
                CreateSlidingLogoCircleSprite(-7, 193, 0, 0, 4, -4, 1) as i16
        );
    } else if crate::gl!(task.data[tTimer]) == 32 {
        crate::gl!(
            task.data[tCircle3SpriteId] =
                CreateSlidingLogoCircleSprite(247, 193, 0, 0, -4, -4, 2) as i16
        );
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(task.data[tTimer] += 1);
    FALSE
}
pub(crate) fn CirclesMeetInSeq_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyLogoCirclesGfx(task);
        DestroyTask(FindTaskIdByFunc(Some(Task_FrontierCirclesMeetInSeq)));
    }
    FALSE
}
pub fn Task_FrontierCirclesCrossInSeq(taskId: u8) {
    while sFrontierCirclesCrossInSeq_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn CirclesCrossInSeq_CreateSprites(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[tTimer]) == 0 {
        crate::gl!(
            task.data[tCircle1SpriteId] =
                CreateSlidingLogoCircleSprite(120, 197, 0, 0, 0, -8, 0) as i16
        );
    } else if crate::gl!(task.data[tTimer]) == 16 {
        crate::gl!(
            task.data[tCircle2SpriteId] =
                CreateSlidingLogoCircleSprite(241, 78, 0, 0, -8, 1, 1) as i16
        );
    } else if crate::gl!(task.data[tTimer]) == 32 {
        crate::gl!(
            task.data[tCircle3SpriteId] =
                CreateSlidingLogoCircleSprite(-1, 78, 0, 0, 8, 1, 2) as i16
        );
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(task.data[tTimer] += 1);
    FALSE
}
pub(crate) fn CirclesCrossInSeq_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyLogoCirclesGfx(task);
        DestroyTask(FindTaskIdByFunc(Some(Task_FrontierCirclesCrossInSeq)));
    }
    FALSE
}
pub fn Task_FrontierCirclesAsymmetricSpiralInSeq(taskId: u8) {
    while sFrontierCirclesAsymmetricSpiralInSeq_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn CirclesAsymmetricSpiralInSeq_CreateSprites(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[tTimer]) == 0 {
        crate::gl!(
            task.data[tCircle1SpriteId] =
                CreateSpiralingLogoCircleSprite(120, 45, 12, 4, 128, 0, -4, 0) as i16
        );
    } else if crate::gl!(task.data[tTimer]) == 16 {
        crate::gl!(
            task.data[tCircle2SpriteId] =
                CreateSpiralingLogoCircleSprite(89, 97, 252, 4, 128, 0, -4, 1) as i16
        );
    } else if crate::gl!(task.data[tTimer]) == 32 {
        crate::gl!(
            task.data[tCircle3SpriteId] =
                CreateSpiralingLogoCircleSprite(151, 97, 132, 4, 128, 0, -4, 2) as i16
        );
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(task.data[tTimer] += 1);
    FALSE
}
pub(crate) fn CirclesAsymmetricSpiralInSeq_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyLogoCirclesGfx(task);
        DestroyTask(FindTaskIdByFunc(Some(
            Task_FrontierCirclesAsymmetricSpiralInSeq,
        )));
    }
    FALSE
}
pub fn Task_FrontierCirclesSymmetricSpiralInSeq(taskId: u8) {
    while sFrontierCirclesSymmetricSpiralInSeq_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn CirclesSymmetricSpiralInSeq_CreateSprites(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[tTimer]) == 0 {
        crate::gl!(
            task.data[tCircle1SpriteId] =
                CreateSpiralingLogoCircleSprite(120, 80, 284, 8, 131, 35, -3, 0) as i16
        );
    } else if crate::gl!(task.data[tTimer]) == 16 {
        crate::gl!(
            task.data[tCircle2SpriteId] =
                CreateSpiralingLogoCircleSprite(120, 80, 44, 8, 131, 35, -3, 1) as i16
        );
    } else if crate::gl!(task.data[tTimer]) == 32 {
        crate::gl!(
            task.data[tCircle3SpriteId] =
                CreateSpiralingLogoCircleSprite(121, 80, 164, 8, 131, 35, -3, 2) as i16
        );
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(task.data[tTimer] += 1);
    FALSE
}
pub(crate) fn CirclesSymmetricSpiralInSeq_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyLogoCirclesGfx(task);
        DestroyTask(FindTaskIdByFunc(Some(
            Task_FrontierCirclesSymmetricSpiralInSeq,
        )));
    }
    FALSE
}
