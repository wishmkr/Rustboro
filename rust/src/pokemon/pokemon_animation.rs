//! Translated from `src/pokemon_animation.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::battle_main::gBattlerPartyIndexes;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::pokemon::{GetNature, gPlayerParty};
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::FreeOamMatrix;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::task::DestroyTask;
use crate::task::{task_get, task_set};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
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
const sDontFlip: usize = 1;
const tPtrHi: usize = 1;
const tPtrLo: usize = 2;
const tAnimId: usize = 3;
const tBattlerId: usize = 4;
const tSpeciesId: usize = 5;
// Data tables (translate with cdata.py): sSpeciesToBackAnimSet sYellowFlashData sVerticalShakeData sMonAnimFunctions sBackAnimationIds sBackAnimNatureModTable sMonAffineAnim_0 sMonAffineAnim_1 sMonAffineAnims sZigzagData sBounceRotateToSidesData sTriangleDownData sShakeYellowFlashData_Fast sShakeYellowFlashData_Normal sShakeYellowFlashData_Slow sShakeYellowFlashData sColors.0

/// `struct PokemonAnimData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PokemonAnimData {
    pub delay: u16,
    pub speed: i16,
    pub runs: i16,
    pub rotation: i16,
    pub data: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonAnimData {}

unsafe impl Sync for PokemonAnimData {}

/// `struct YellowFlashData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct YellowFlashData {
    pub isYellow: u8,
    pub time: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for YellowFlashData {}

unsafe impl Sync for YellowFlashData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PokemonAnimData>() == 12);
    assert!(offset_of!(PokemonAnimData, delay) == 0);
    assert!(offset_of!(PokemonAnimData, speed) == 2);
    assert!(offset_of!(PokemonAnimData, runs) == 4);
    assert!(offset_of!(PokemonAnimData, rotation) == 6);
    assert!(offset_of!(PokemonAnimData, data) == 8);
    assert!(size_of::<YellowFlashData>() == 4);
    assert!(offset_of!(YellowFlashData, isYellow) == 0);
    assert!(offset_of!(YellowFlashData, time) == 1);
};

const SHAKEGLOW_BLUE: i16 = 2;
const SHAKEGLOW_GREEN: i16 = 1;
const SHAKEGLOW_RED: i16 = 0;

static sBackAnimNatureModTable: Table<CArray<u8, 25>> =
    Table((&raw const crate::data::pokemon_animation::sBackAnimNatureModTable).cast());
static sBackAnimationIds: Table<CArray<u8, 75>> =
    Table((&raw const crate::data::pokemon_animation::sBackAnimationIds).cast());
static sBounceRotateToSidesData: Table<CArray<CArray<CArray<i8, 3>, 8>, 2>> =
    Table((&raw const crate::data::pokemon_animation::sBounceRotateToSidesData).cast());
static sColors_0: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::pokemon_animation::sColors_0).cast());
static sMonAffineAnims: Table<CArray<crate::global::Rom<AffineAnimCmd>, 2>> =
    Table((&raw const crate::data::pokemon_animation::sMonAffineAnims).cast());
static sMonAnimFunctions: Table<CArray<Option<fn(crate::global::Ref<Sprite>)>, 151>> =
    Table((&raw const crate::data::pokemon_animation::sMonAnimFunctions).cast());
static sShakeYellowFlashData: Table<CArray<crate::global::Link<YellowFlashData>, 3>> =
    Table((&raw const crate::data::pokemon_animation::sShakeYellowFlashData).cast());
static sSpeciesToBackAnimSet: Table<CArray<u8, 412>> =
    Table((&raw const crate::data::pokemon_animation::sSpeciesToBackAnimSet).cast());
static sTriangleDownData: Table<CArray<CArray<i8, 3>, 4>> =
    Table((&raw const crate::data::pokemon_animation::sTriangleDownData).cast());
static sVerticalShakeData: Table<CArray<CArray<u8, 2>, 4>> =
    Table((&raw const crate::data::pokemon_animation::sVerticalShakeData).cast());
static sYellowFlashData: Table<CArray<CArray<u8, 2>, 14>> =
    Table((&raw const crate::data::pokemon_animation::sYellowFlashData).cast());
static sZigzagData: Table<CArray<CArray<i8, 3>, 10>> =
    Table((&raw const crate::data::pokemon_animation::sZigzagData).cast());

pub(crate) static sAnims: crate::global::Global<CArray<PokemonAnimData, 4>> =
    crate::global::Global::new(zeroed());
pub(crate) static sAnimIdx: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sIsSummaryAnim: crate::global::Global<u32> = crate::global::Global::new(0);

/// `ObjAffineSet` with this module's view of its types.
#[inline]
fn ObjAffineSet(
    a0: &crate::global::Global<ObjAffineSrcData>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: i32,
) {
    unsafe {
        crate::syscall::ObjAffineSet(a0.as_ptr() as _, a1.ptr(), a2, a3);
    }
}

pub(crate) fn MonAnimDummySpriteCallback(sprite: &crate::global::Global<Sprite>) {}
fn SetPosForRotation(
    sprite: &crate::global::Global<Sprite>,
    index: u16,
    mut amplitudeX: i16,
    mut amplitudeY: i16,
) {
    amplitudeX *= -1;
    amplitudeY *= -1;
    let xAdder: i16 = Cos(index as i16, amplitudeX) - Sin(index as i16, amplitudeY);
    let yAdder: i16 = Cos(index as i16, amplitudeY) + Sin(index as i16, amplitudeX);
    amplitudeX *= -1;
    amplitudeY *= -1;
    crate::gl!(sprite.x2 = xAdder + amplitudeX);
    crate::gl!(sprite.y2 = yAdder + amplitudeY);
}
pub fn GetSpeciesBackAnimSet(species: u16) -> u8 {
    if sSpeciesToBackAnimSet[species] != BACK_ANIM_NONE {
        return sSpeciesToBackAnimSet[species] - 1;
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Task_HandleMonAnimation(taskId: u8) {
    let sprite: &crate::global::Global<Sprite> = crate::global::cell(
        ((task_get(taskId, 1) as i32) << 16 | task_get(taskId, 2) as u16 as i32) as usize
            as *mut Sprite,
    );
    if task_get(taskId, 0) == 0 {
        task_set(taskId, tBattlerId, crate::gl!(sprite.data[0]));
        task_set(taskId, tSpeciesId, crate::gl!(sprite.data[2]));
        crate::gl!(sprite.data[1] = TRUE as i16);
        crate::gl!(sprite.data[0] = 0);
        for i in 2..8u32 {
            crate::gl!(sprite.data[i] = 0);
        }
        crate::gl!(sprite.callback = sMonAnimFunctions[task_get(taskId, tAnimId)]);
        sIsSummaryAnim.set(FALSE as u32);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    }
    if crate::gl!(sprite.callback) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>)) {
        crate::gl!(sprite.data[0] = task_get(taskId, tBattlerId));
        crate::gl!(sprite.data[2] = task_get(taskId, tSpeciesId));
        crate::gl!(sprite.data[1] = 0);
        DestroyTask(taskId);
    }
}
pub fn LaunchAnimationTaskForFrontSprite(sprite: crate::global::Loan<'_, Sprite>, frontAnimId: u8) {
    let taskId: u8 = CreateTask(Some(Task_HandleMonAnimation), 128);
    task_set(taskId, tPtrHi, (sprite.ptr() as usize as u32 >> 16) as i16);
    task_set(taskId, tPtrLo, sprite.ptr() as usize as u32 as i16);
    task_set(taskId, tAnimId, frontAnimId as i16);
}
pub fn StartMonSummaryAnimation(sprite: &crate::global::Global<Sprite>, frontAnimId: u8) {
    sIsSummaryAnim.set(TRUE as u32);
    crate::gl!(sprite.callback = sMonAnimFunctions[frontAnimId]);
}
pub fn LaunchAnimationTaskForBackSprite(sprite: crate::global::Loan<'_, Sprite>, backAnimSet: u8) {
    let taskId: u8 = CreateTask(Some(Task_HandleMonAnimation), 128);
    task_set(taskId, tPtrHi, (sprite.ptr() as usize as u32 >> 16) as i16);
    task_set(taskId, tPtrLo, sprite.ptr() as usize as u32 as i16);
    let battler: u8 = (*sprite).data[0] as u8;
    let nature: u8 = GetNature(crate::gl!(
        &gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]
    ));
    let animId: u8 = 3 * backAnimSet + sBackAnimNatureModTable[nature];
    task_set(taskId, tAnimId, sBackAnimationIds[animId] as i16);
}
pub fn SetSpriteCB_MonAnimDummy(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.callback = Some(MonAnimDummySpriteCallback));
}
fn SetAffineData(sprite: &crate::global::Global<Sprite>, xScale: i16, yScale: i16, rotation: u16) {
    let mut matrixNum: u8 = 0;
    let mut affineSrcData: ObjAffineSrcData = zeroed();
    let mut dest: OamMatrix = zeroed();
    affineSrcData.xScale = xScale;
    affineSrcData.yScale = yScale;
    affineSrcData.rotation = rotation;
    matrixNum = crate::gl!(sprite.oam.matrixNum()) as u8;
    ObjAffineSet(
        crate::global::lend(&mut affineSrcData),
        crate::global::Loan::of(&mut dest).cast(),
        1,
        2,
    );
    crate::gl!((crate::global::oam_matrices())[matrixNum].a = dest.a);
    crate::gl!((crate::global::oam_matrices())[matrixNum].b = dest.b);
    crate::gl!((crate::global::oam_matrices())[matrixNum].c = dest.c);
    crate::gl!((crate::global::oam_matrices())[matrixNum].d = dest.d);
}
fn HandleStartAffineAnim(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
    crate::gl!(sprite.affineAnims = crate::global::Rom::of(&sMonAffineAnims[0]));
    if sIsSummaryAnim.get() == TRUE as u32 {
        InitSpriteAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[sDontFlip]) == 0 {
        StartSpriteAffineAnim(sprite, 1);
    } else {
        StartSpriteAffineAnim(sprite, 0);
    }
    CalcCenterToCornerVec(
        sprite,
        crate::gl!(sprite.oam.shape()) as u8,
        crate::gl!(sprite.oam.size()) as u8,
        crate::gl!(sprite.oam.affineMode()) as u8,
    );
    crate::gl!(sprite.set_affineAnimPaused(TRUE));
}
fn HandleSetAffineData(
    sprite: &crate::global::Global<Sprite>,
    mut xScale: i16,
    yScale: i16,
    mut rotation: u16,
) {
    if crate::gl!(sprite.data[sDontFlip]) == 0 {
        xScale *= -1;
        rotation *= 65535;
    }
    SetAffineData(sprite, xScale, yScale, rotation);
}
fn TryFlipX(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sDontFlip]) == 0 {
        crate::gl!(sprite.x2 *= -1);
    }
}
fn InitAnimData(id: u8) -> u32 {
    if id >= MAX_BATTLERS_COUNT {
        return FALSE as u32;
    } else {
        crate::gl!(sAnims[id].rotation = 0);
        crate::gl!(sAnims[id].delay = 0);
        crate::gl!(sAnims[id].runs = 1);
        crate::gl!(sAnims[id].speed = 0);
        crate::gl!(sAnims[id].data = 0);
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn AddNewAnim() -> u8 {
    sAnimIdx.set(((sAnimIdx.get() as i32 + 1) % 4) as u8);
    InitAnimData(sAnimIdx.get());
    sAnimIdx.get()
}
fn ResetSpriteAfterAnim(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    CalcCenterToCornerVec(
        sprite,
        crate::gl!(sprite.oam.shape()) as u8,
        crate::gl!(sprite.oam.size()) as u8,
        crate::gl!(sprite.oam.affineMode()) as u8,
    );
    if sIsSummaryAnim.get() == TRUE as u32 {
        if crate::gl!(sprite.data[sDontFlip]) == 0 {
            crate::gl!(sprite.set_hFlip(TRUE as u16));
        } else {
            crate::gl!(sprite.set_hFlip(FALSE as u16));
        }
        FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
        crate::gl!(sprite.oam.set_matrixNum(
            crate::gl!(sprite.oam.matrixNum()) | (crate::gl!(sprite.hFlip()) as u32) << 3
        ));
        crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
    }
}
pub(crate) fn Anim_CircularStretchTwice(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 40 {
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        let var: i16 = (crate::gl!(sprite.data[2]) as i32 * 512 / 40 % 256) as i16;
        crate::gl!(sprite.data[4] = Sin(var, 32) + 256);
        crate::gl!(sprite.data[5] = Cos(var, 32) + 256);
        HandleSetAffineData(
            sprite,
            crate::gl!(sprite.data[4]),
            crate::gl!(sprite.data[5]),
            0,
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_HorizontalVibrate(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) > 40 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
    } else {
        let mut sign: i8 = 0;
        if crate::gl!(sprite.data[2]) as i32 & 1 == 0 {
            sign = 1;
        } else {
            sign = -1;
        }
        crate::gl!(
            sprite.x2 = Sin(
                (crate::gl!(sprite.data[2]) as i32 * 128 / 40 % 256) as i16,
                6
            ) * sign as i16
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn HorizontalSlide(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > crate::gl!(sprite.data[0]) {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
    } else {
        crate::gl!(
            sprite.x2 = Sin(
                (div_i32(
                    crate::gl!(sprite.data[2]) as i32 * 384,
                    crate::gl!(sprite.data[0]) as i32
                ) % 256) as i16,
                6,
            )
        );
    }
    crate::gl!(sprite.data[2] += 1);
    TryFlipX(sprite);
}
pub(crate) fn Anim_HorizontalSlide(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 40);
    HorizontalSlide(sprite);
    crate::gl!(sprite.callback = Some(HorizontalSlide));
}
pub(crate) fn VerticalSlide(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > crate::gl!(sprite.data[0]) {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.y2 = 0);
    } else {
        crate::gl!(
            sprite.y2 = -Sin(
                (div_i32(
                    crate::gl!(sprite.data[2]) as i32 * 384,
                    crate::gl!(sprite.data[0]) as i32
                ) % 256) as i16,
                6,
            )
        );
    }
    crate::gl!(sprite.data[2] += 1);
    TryFlipX(sprite);
}
pub(crate) fn Anim_VerticalSlide(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 40);
    VerticalSlide(sprite);
    crate::gl!(sprite.callback = Some(VerticalSlide));
}
pub(crate) fn VerticalJumps(sprite: &crate::global::Global<Sprite>) {
    let mut counter: i32 = crate::gl!(sprite.data[2]) as i32;
    if counter > 384 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
    } else {
        let divCounter: i16 = (counter / 128) as i16;
        match divCounter {
            0 | 1 => {
                crate::gl!(
                    sprite.y2 = -Sin((counter % 128) as i16, crate::gl!(sprite.data[0]) * 2)
                );
            }
            2 | 3 => {
                counter -= 256;
                crate::gl!(sprite.y2 = -Sin(counter as i16, crate::gl!(sprite.data[0]) * 3));
            }
            _ => {}
        }
    }
    crate::gl!(sprite.data[2] += 12);
}
pub(crate) fn Anim_VerticalJumps_Big(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 4);
    VerticalJumps(sprite);
    crate::gl!(sprite.callback = Some(VerticalJumps));
}
pub(crate) fn Anim_VerticalJumpsHorizontalJumps(sprite: &crate::global::Global<Sprite>) {
    let mut counter: i32 = crate::gl!(sprite.data[2]) as i32;
    if counter > 768 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
    } else {
        let divCounter: i16 = (counter / 128) as i16;
        match divCounter {
            0 | 1 => {
                crate::gl!(sprite.x2 = 0);
            }
            2 => {
                counter = 0;
            }
            3 => {
                crate::gl!(sprite.x2 = (-(counter % 128 * 8) / 128) as i16);
            }
            4 => {
                crate::gl!(sprite.x2 = (counter % 128 / 8) as i16 - 8);
            }
            5 => {
                crate::gl!(sprite.x2 = (-(counter % 128 * 8) / 128) as i16 + 8);
            }
            _ => {}
        }
        crate::gl!(sprite.y2 = -Sin((counter % 128) as i16, 8));
    }
    crate::gl!(sprite.data[2] += 12);
}
pub(crate) fn Anim_GrowVibrate(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 40 {
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        let index: i16 = (crate::gl!(sprite.data[2]) as i32 * 256 / 40 % 256) as i16;
        if crate::gl!(sprite.data[2]) % 2 == 0 {
            crate::gl!(sprite.data[4] = Sin(index, 32) + 256);
            crate::gl!(sprite.data[5] = Sin(index, 32) + 256);
        } else {
            crate::gl!(sprite.data[4] = Sin(index, 8) + 256);
            crate::gl!(sprite.data[5] = Sin(index, 8) + 256);
        }
        HandleSetAffineData(
            sprite,
            crate::gl!(sprite.data[4]),
            crate::gl!(sprite.data[5]),
            0,
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Zigzag(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[3] = 0);
    }
    if sZigzagData[crate::gl!(sprite.data[3])][2] as i16 == crate::gl!(sprite.data[2]) {
        if sZigzagData[crate::gl!(sprite.data[3])][2] == 0 {
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        } else {
            crate::gl!(sprite.data[3] += 1);
            crate::gl!(sprite.data[2] = 0);
        }
    }
    if sZigzagData[crate::gl!(sprite.data[3])][2] == 0 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.x2 += sZigzagData[crate::gl!(sprite.data[3])][0] as i16);
        crate::gl!(sprite.y2 += sZigzagData[crate::gl!(sprite.data[3])][1] as i16);
        crate::gl!(sprite.data[2] += 1);
        TryFlipX(sprite);
    }
}
pub(crate) fn Anim_ZigzagFast(sprite: &crate::global::Global<Sprite>) {
    Zigzag(sprite);
    crate::gl!(sprite.callback = Some(Zigzag));
}
pub(crate) fn HorizontalShake(sprite: &crate::global::Global<Sprite>) {
    let counter: i32 = crate::gl!(sprite.data[2]) as i32;
    if counter > 2304 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
    } else {
        crate::gl!(sprite.x2 = Sin((counter % 256) as i16, crate::gl!(sprite.data[7])));
    }
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
}
pub(crate) fn Anim_HorizontalShake(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 60);
    crate::gl!(sprite.data[7] = 3);
    HorizontalShake(sprite);
    crate::gl!(sprite.callback = Some(HorizontalShake));
}
pub(crate) fn VerticalShake(sprite: &crate::global::Global<Sprite>) {
    let counter: i32 = crate::gl!(sprite.data[2]) as i32;
    if counter > 2304 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.y2 = 0);
    } else {
        crate::gl!(sprite.y2 = Sin((counter % 256) as i16, 3));
    }
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
}
pub(crate) fn Anim_VerticalShake(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 60);
    VerticalShake(sprite);
    crate::gl!(sprite.callback = Some(VerticalShake));
}
pub(crate) fn Anim_CircularVibrate(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) > 512 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
    } else {
        let mut sign: i8 = 0;
        if crate::gl!(sprite.data[2]) as i32 & 1 == 0 {
            sign = 1;
        } else {
            sign = -1;
        }
        let amplitude: i32 = Sin(crate::gl!(sprite.data[2]) / 4, 8) as i32;
        let index: i32 = (crate::gl!(sprite.data[2]) % 256) as i32;
        crate::gl!(sprite.y2 = Sin(index as i16, amplitude as i16) * sign as i16);
        crate::gl!(sprite.x2 = Cos(index as i16, amplitude as i16) * sign as i16);
    }
    crate::gl!(sprite.data[2] += 9);
}
pub(crate) fn Twist(sprite: &crate::global::Global<Sprite>) {
    let id: i16 = crate::gl!(sprite.data[0]);
    if crate::gl!(sAnims[id].delay) != 0 {
        crate::gl!(sAnims[id].delay -= 1);
    } else {
        if crate::gl!(sprite.data[2]) == 0 && crate::gl!(sAnims[id].data) == 0 {
            HandleStartAffineAnim(sprite);
            crate::gl!(sAnims[id].data += 1);
        }
        if crate::gl!(sprite.data[2]) > crate::gl!(sAnims[id].rotation) {
            HandleSetAffineData(sprite, 256, 256, 0);
            if crate::gl!(sAnims[id].runs) > 1 {
                crate::gl!(sAnims[id].runs -= 1);
                crate::gl!(sAnims[id].delay = 10);
                crate::gl!(sprite.data[2] = 0);
            } else {
                ResetSpriteAfterAnim(sprite);
                crate::gl!(sprite.callback = Some(WaitAnimEnd));
            }
        } else {
            crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[2]) % 256, 4096));
            HandleSetAffineData(sprite, 256, 256, crate::gl!(sprite.data[6]) as u16);
        }
        crate::gl!(sprite.data[2] += 16);
    }
}
pub(crate) fn Anim_Twist(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 512);
    crate::gl!(sAnims[id].delay = 0);
    Twist(sprite);
    crate::gl!(sprite.callback = Some(Twist));
}
pub(crate) fn Spin(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = crate::gl!(sprite.data[0]) as u8;
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32 > crate::gl!(sAnims[id].delay) as i32 {
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(
            sprite.data[6] = div_i32(0x10000, crate::gl!(sAnims[id].data) as i32) as i16
                * crate::gl!(sprite.data[2])
        );
        HandleSetAffineData(sprite, 256, 256, crate::gl!(sprite.data[6]) as u16);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_Spin_Long(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].delay = 60);
    crate::gl!(sAnims[id].data = 20);
    Spin(sprite);
    crate::gl!(sprite.callback = Some(Spin));
}
pub(crate) fn CircleCounterclockwise(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = crate::gl!(sprite.data[0]) as u8;
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > crate::gl!(sAnims[id].rotation) {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        let index: i16 = ((crate::gl!(sprite.data[2]) as i32 + 192) % 256) as i16;
        crate::gl!(sprite.x2 = -Cos(index, crate::gl!(sAnims[id].data) * 2));
        crate::gl!(
            sprite.y2 = Sin(index, crate::gl!(sAnims[id].data)) + crate::gl!(sAnims[id].data)
        );
    }
    crate::gl!(sprite.data[2] += crate::gl!(sAnims[id].speed));
    TryFlipX(sprite);
}
pub(crate) fn Anim_CircleCounterclockwise(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 512);
    crate::gl!(sAnims[id].data = 6);
    crate::gl!(sAnims[id].speed = 24);
    CircleCounterclockwise(sprite);
    crate::gl!(sprite.callback = Some(CircleCounterclockwise));
}
pub(crate) fn Anim_GlowBlack(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
    }
    if crate::gl!(sprite.data[2]) > 128 {
        BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 0);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[2]), 16));
        BlendPalette(
            crate::gl!(sprite.data[7]) as u16,
            16,
            crate::gl!(sprite.data[6]) as u8,
            0,
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_HorizontalStretch(sprite: &crate::global::Global<Sprite>) {
    let mut index1: i16 = 0;
    let mut index2: i16 = 0;
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 40 {
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        index2 = (crate::gl!(sprite.data[2]) as i32 * 128 / 40) as i16;
        if crate::gl!(sprite.data[2]) >= 10 && crate::gl!(sprite.data[2]) <= 29 {
            crate::gl!(sprite.data[7] += 51);
            index1 = 0xFF & crate::gl!(sprite.data[7]);
        }
        if crate::gl!(sprite.data[sDontFlip]) == 0 {
            crate::gl!(sprite.data[4] = Sin(index2, 40) - 256 + Sin(index1, 16));
        } else {
            crate::gl!(sprite.data[4] = 256 - Sin(index2, 40) - Sin(index1, 16));
        }
        crate::gl!(sprite.data[5] = Sin(index2, 16) + 256);
        SetAffineData(
            sprite,
            crate::gl!(sprite.data[4]),
            crate::gl!(sprite.data[5]),
            0,
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_VerticalStretch(sprite: &crate::global::Global<Sprite>) {
    let mut posY: i16 = 0;
    let mut index1: i16 = 0;
    let mut index2: i16 = 0;
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 40 {
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.y2 = posY);
    } else {
        index2 = (crate::gl!(sprite.data[2]) as i32 * 128 / 40) as i16;
        if crate::gl!(sprite.data[2]) >= 10 && crate::gl!(sprite.data[2]) <= 29 {
            crate::gl!(sprite.data[7] += 51);
            index1 = 0xFF & crate::gl!(sprite.data[7]);
        }
        if crate::gl!(sprite.data[sDontFlip]) == 0 {
            crate::gl!(sprite.data[4] = -Sin(index2, 16) - 256);
        } else {
            crate::gl!(sprite.data[4] = Sin(index2, 16) + 256);
        }
        crate::gl!(sprite.data[5] = 256 - Sin(index2, 40) - Sin(index1, 8));
        if crate::gl!(sprite.data[5]) != 256 {
            posY = ((256 - crate::gl!(sprite.data[5]) as i32) / 8) as i16;
        }
        crate::gl!(sprite.y2 = -posY);
        SetAffineData(
            sprite,
            crate::gl!(sprite.data[4]),
            crate::gl!(sprite.data[5]),
            0,
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn VerticalShakeTwice(sprite: &crate::global::Global<Sprite>) {
    let index: u8 = crate::gl!(sprite.data[2]) as u8;
    let var7: u8 = crate::gl!(sprite.data[6]) as u8;
    let var5: u8 = sVerticalShakeData[crate::gl!(sprite.data[5])][0];
    let var6: u8 = sVerticalShakeData[crate::gl!(sprite.data[5])][1];
    let mut amplitude: u8 = 0;
    if var5 != 254 {
        amplitude = div_i32((var6 as i32 - var7 as i32) * var5 as i32, var6 as i32) as u8;
    } else {
        amplitude = 0;
    }
    if var5 == 255 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.y2 = 0);
    } else {
        crate::gl!(sprite.y2 = Sin(index as i16, amplitude as i16));
        if var7 == var6 {
            crate::gl!(sprite.data[5] += 1);
            crate::gl!(sprite.data[6] = 0);
        } else {
            crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
            crate::gl!(sprite.data[6] += 1);
        }
    }
}
pub(crate) fn Anim_VerticalShakeTwice(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 48);
    VerticalShakeTwice(sprite);
    crate::gl!(sprite.callback = Some(VerticalShakeTwice));
}
pub(crate) fn Anim_TipMoveForward(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    let counter: u8 = crate::gl!(sprite.data[2]) as u8;
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 35 {
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
    } else {
        let index: i16 = ((counter as i32 - 10) * 128 / 20) as i16;
        if counter < 10 {
            HandleSetAffineData(sprite, 256, 256, (counter as i32 / 2) as u16 * 512);
        } else if (10..=29).contains(&counter) {
            crate::gl!(sprite.x2 = -Sin(index, 5));
        } else {
            HandleSetAffineData(sprite, 256, 256, ((35 - counter as i32) / 2) as u16 * 1024);
        }
    }
    crate::gl!(sprite.data[2] += 1);
    TryFlipX(sprite);
}
pub(crate) fn Anim_HorizontalPivot(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 100 {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.y2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        let index: i16 = (crate::gl!(sprite.data[2]) as i32 * 256 / 100) as i16;
        crate::gl!(sprite.y2 = Sin(index, 10));
        HandleSetAffineData(sprite, 256, 256, Sin(index, 3276) as u16);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn VerticalSlideWobble(sprite: &crate::global::Global<Sprite>) {
    let mut var: i32 = 0;
    let mut index: i16 = 0;
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 100 {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.y2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        index = (crate::gl!(sprite.data[2]) as i32 * 256 / 100) as i16;
        var = crate::gl!(sprite.data[2]) as i32 * 512 / 100;
        var &= 0xFF;
        crate::gl!(sprite.y2 = Sin(index, crate::gl!(sprite.data[0])));
        HandleSetAffineData(sprite, 256, 256, Sin(var as i16, 3276) as u16);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_VerticalSlideWobble(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 10);
    VerticalSlideWobble(sprite);
    crate::gl!(sprite.callback = Some(VerticalSlideWobble));
}
pub(crate) fn RisingWobble(sprite: &crate::global::Global<Sprite>) {
    let mut var: i32 = 0;
    let mut index: i16 = 0;
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 100 {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.y2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        index = (crate::gl!(sprite.data[2]) as i32 * 256 / 100) as i16;
        var = crate::gl!(sprite.data[2]) as i32 * 512 / 100;
        var &= 0xFF;
        crate::gl!(sprite.y2 = -Sin(index / 2, crate::gl!(sprite.data[0]) * 2));
        HandleSetAffineData(sprite, 256, 256, Sin(var as i16, 3276) as u16);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_RisingWobble(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 5);
    RisingWobble(sprite);
    crate::gl!(sprite.callback = Some(RisingWobble));
}
pub(crate) fn Anim_HorizontalSlideWobble(sprite: &crate::global::Global<Sprite>) {
    let mut index: i16 = 0;
    TryFlipX(sprite);
    let mut var: i32 = 0;
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    if crate::gl!(sprite.data[2]) > 100 {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        index = (crate::gl!(sprite.data[2]) as i32 * 256 / 100) as i16;
        var = crate::gl!(sprite.data[2]) as i32 * 512 / 100;
        var &= 0xFF;
        crate::gl!(sprite.x2 = Sin(index, 8));
        HandleSetAffineData(sprite, 256, 256, Sin(var as i16, 3276) as u16);
    }
    crate::gl!(sprite.data[2] += 1);
    TryFlipX(sprite);
}
pub(crate) fn VerticalSquishBounce(sprite: &crate::global::Global<Sprite>) {
    let mut posY: i16 = 0;
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[3] = 0);
    }
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) as i32 > crate::gl!(sprite.data[0]) as i32 * 3 {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.y2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        let yScale: i16 = Sin(crate::gl!(sprite.data[4]), 32) + 256;
        if crate::gl!(sprite.data[2]) > crate::gl!(sprite.data[0])
            && (crate::gl!(sprite.data[2]) as i32) < crate::gl!(sprite.data[0]) as i32 * 2
        {
            crate::gl!(sprite.data[3] += div_i32(128, crate::gl!(sprite.data[0]) as i32) as i16);
        }
        if yScale > 256 {
            posY = ((256 - yScale as i32) / 8) as i16;
        }
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[3]), 10) - posY);
        HandleSetAffineData(sprite, 256 - Sin(crate::gl!(sprite.data[4]), 32), yScale, 0);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(
            sprite.data[4] = (crate::gl!(sprite.data[4])
                + div_i32(128, crate::gl!(sprite.data[0]) as i32) as i16)
                & 0xFF
        );
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_VerticalSquishBounce(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 16);
    VerticalSquishBounce(sprite);
    crate::gl!(sprite.callback = Some(VerticalSquishBounce));
}
fn ShrinkGrow(sprite: &crate::global::Global<Sprite>) {
    let mut posY: i16 = 0;
    if crate::gl!(sprite.data[2]) as i32
        > div_i32(128, crate::gl!(sprite.data[6]) as i32) * crate::gl!(sprite.data[7]) as i32
    {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.y2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        let yScale: i16 = Sin(crate::gl!(sprite.data[4]), 32) + 256;
        if yScale > 256 {
            posY = ((256 - yScale as i32) / 8) as i16;
        }
        crate::gl!(sprite.y2 = -posY);
        HandleSetAffineData(sprite, Sin(crate::gl!(sprite.data[4]), 48) + 256, yScale, 0);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(
            sprite.data[4] = (crate::gl!(sprite.data[4]) + crate::gl!(sprite.data[6])) & 0xFF
        );
    }
}
pub(crate) fn Anim_ShrinkGrow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[7] = 3);
        crate::gl!(sprite.data[6] = 8);
    }
    ShrinkGrow(sprite);
}
pub(crate) fn BounceRotateToSides(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    let structId: u8 = crate::gl!(sprite.data[0]) as u8;
    let var: i16 = crate::gl!(sAnims[structId].rotation);
    let r9: i8 =
        sBounceRotateToSidesData[crate::gl!(sAnims[structId].data)][crate::gl!(sprite.data[4])][0];
    let r10: i16 = sBounceRotateToSidesData[crate::gl!(sAnims[structId].data)]
        [crate::gl!(sprite.data[4])][1] as i16
        - r9 as i16;
    let arrId: u32 = crate::gl!(sAnims[structId].data) as u32;
    let r7: i16 = crate::gl!(sprite.data[3]);
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
    }
    if sBounceRotateToSidesData[arrId][crate::gl!(sprite.data[4])][2] == 0 {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(
            sprite.y2 = -Sin(
                div_i32(
                    r7 as i32 * 128,
                    sBounceRotateToSidesData[arrId][crate::gl!(sprite.data[4])][2] as i32,
                ) as i16,
                10,
            )
        );
        crate::gl!(
            sprite.x2 = div_i32(
                r10 as i32 * r7 as i32,
                sBounceRotateToSidesData[arrId][crate::gl!(sprite.data[4])][2] as i32,
            ) as i16
                + r9 as i16
        );
        let rotation: u16 = (-(var as i32 * crate::gl!(sprite.x2) as i32) / 8) as u16;
        HandleSetAffineData(sprite, 256, 256, rotation);
        if r7 == sBounceRotateToSidesData[arrId][crate::gl!(sprite.data[4])][2] as i16 {
            crate::gl!(sprite.data[4] += 1);
            crate::gl!(sprite.data[3] = 0);
        } else {
            crate::gl!(sprite.data[3] += 1);
        }
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_BounceRotateToSides(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 4096);
    crate::gl!(sAnims[id].data = crate::gl!(sprite.data[6]));
    BounceRotateToSides(sprite);
    crate::gl!(sprite.callback = Some(BounceRotateToSides));
}
pub(crate) fn Anim_GlowOrange(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
    }
    if crate::gl!(sprite.data[2]) > 128 {
        BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 735);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[2]), 12));
        BlendPalette(
            crate::gl!(sprite.data[7]) as u16,
            16,
            crate::gl!(sprite.data[6]) as u8,
            735,
        );
    }
    crate::gl!(sprite.data[2] += 2);
}
pub(crate) fn Anim_GlowRed(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
    }
    if crate::gl!(sprite.data[2]) > 128 {
        BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 31);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[2]), 12));
        BlendPalette(
            crate::gl!(sprite.data[7]) as u16,
            16,
            crate::gl!(sprite.data[6]) as u8,
            31,
        );
    }
    crate::gl!(sprite.data[2] += 2);
}
pub(crate) fn Anim_GlowBlue(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
    }
    if crate::gl!(sprite.data[2]) > 128 {
        BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 31744);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[2]), 12));
        BlendPalette(
            crate::gl!(sprite.data[7]) as u16,
            16,
            crate::gl!(sprite.data[6]) as u8,
            31744,
        );
    }
    crate::gl!(sprite.data[2] += 2);
}
pub(crate) fn Anim_GlowYellow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
    }
    if crate::gl!(sprite.data[2]) > 128 {
        BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 1023);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[2]), 12));
        BlendPalette(
            crate::gl!(sprite.data[7]) as u16,
            16,
            crate::gl!(sprite.data[6]) as u8,
            1023,
        );
    }
    crate::gl!(sprite.data[2] += 2);
}
pub(crate) fn Anim_GlowPurple(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
    }
    if crate::gl!(sprite.data[2]) > 128 {
        BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 24600);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[2]), 12));
        BlendPalette(
            crate::gl!(sprite.data[7]) as u16,
            16,
            crate::gl!(sprite.data[6]) as u8,
            24600,
        );
    }
    crate::gl!(sprite.data[2] += 2);
}
pub(crate) fn Anim_BackAndLunge(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.callback = Some(BackAndLunge_0));
}
pub(crate) fn BackAndLunge_0(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if ({
        crate::gl!(sprite.x2 += 1);
        crate::gl!(sprite.x2)
    }) > 7
    {
        crate::gl!(sprite.x2 = 8);
        crate::gl!(sprite.data[7] = 2);
        crate::gl!(sprite.callback = Some(BackAndLunge_1));
    }
    TryFlipX(sprite);
}
pub(crate) fn BackAndLunge_1(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 -= crate::gl!(sprite.data[7]));
    crate::gl!(sprite.data[7] += 1);
    if crate::gl!(sprite.x2) <= 0 {
        let mut var: u8 = crate::gl!(sprite.data[7]) as u8;
        crate::gl!(sprite.data[6] = 0);
        let mut subResult: i16 = crate::gl!(sprite.x2);
        loop {
            subResult -= var as i16;
            crate::gl!(sprite.data[6] += 1);
            var += 1;
            if subResult <= -8 {
                break;
            }
        }
        crate::gl!(sprite.data[5] = 1);
        crate::gl!(sprite.callback = Some(BackAndLunge_2));
    }
    TryFlipX(sprite);
}
pub(crate) fn BackAndLunge_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 -= crate::gl!(sprite.data[7]));
    crate::gl!(sprite.data[7] += 1);
    let rotation: u8 = div_i32(
        crate::gl!(sprite.data[5]) as i32 * 6,
        crate::gl!(sprite.data[6]) as i32,
    ) as u8;
    if ({
        crate::gl!(sprite.data[5] += 1);
        crate::gl!(sprite.data[5])
    }) > crate::gl!(sprite.data[6])
    {
        crate::gl!(sprite.data[5] = crate::gl!(sprite.data[6]));
    }
    HandleSetAffineData(sprite, 256, 256, rotation as u16 * 256);
    if crate::gl!(sprite.x2) < -8 {
        crate::gl!(sprite.x2 = -8);
        crate::gl!(sprite.data[4] = 2);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[2] = rotation as i16);
        crate::gl!(sprite.callback = Some(BackAndLunge_3));
    }
    TryFlipX(sprite);
}
pub(crate) fn BackAndLunge_3(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[3]) > 11 {
        crate::gl!(sprite.data[2] -= 2);
        if crate::gl!(sprite.data[2]) < 0 {
            crate::gl!(sprite.data[2] = 0);
        }
        HandleSetAffineData(sprite, 256, 256, (crate::gl!(sprite.data[2]) as u16) << 8);
        if crate::gl!(sprite.data[2]) == 0 {
            crate::gl!(sprite.callback = Some(BackAndLunge_4));
        }
    } else {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[4]));
        crate::gl!(sprite.data[4] *= -1);
        crate::gl!(sprite.data[3] += 1);
    }
    TryFlipX(sprite);
}
pub(crate) fn BackAndLunge_4(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 += 2);
    if crate::gl!(sprite.x2) > 0 {
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_BackFlip(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.callback = Some(BackFlip_0));
}
pub(crate) fn BackFlip_0(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 += 1);
    crate::gl!(sprite.y2 -= 1);
    if crate::gl!(sprite.x2) % 2 == 0 && crate::gl!(sprite.data[3]) <= 0 {
        crate::gl!(sprite.data[3] = 10);
    }
    if crate::gl!(sprite.x2) > 7 {
        crate::gl!(sprite.x2 = 8);
        crate::gl!(sprite.y2 = -8);
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.callback = Some(BackFlip_1));
    }
    TryFlipX(sprite);
}
pub(crate) fn BackFlip_1(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[4]), 16) - 8);
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[4]), 16) - 8);
    if crate::gl!(sprite.data[4]) > 63 {
        crate::gl!(sprite.data[2] = 160);
        crate::gl!(sprite.data[3] = 10);
        crate::gl!(sprite.callback = Some(BackFlip_2));
    }
    crate::gl!(sprite.data[4] += 8);
    if crate::gl!(sprite.data[4]) > 64 {
        crate::gl!(sprite.data[4] = 64);
    }
    TryFlipX(sprite);
}
pub(crate) fn BackFlip_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[3]) > 0 {
        crate::gl!(sprite.data[3] -= 1);
    } else {
        crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[2]), 5) - 4);
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[2]), 5) + 4);
        crate::gl!(sprite.data[2] -= 4);
        let rotation: u32 = crate::gl!(sprite.data[2]) as u32 - 32;
        HandleSetAffineData(sprite, 256, 256, rotation as u16 * 512);
        if crate::gl!(sprite.data[2]) <= 32 {
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.y2 = 0);
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        }
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_Flicker(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[3]) > 0 {
        crate::gl!(sprite.data[3] -= 1);
    } else {
        crate::gl!(
            sprite.data[4] = (if crate::gl!(sprite.data[4]) == 0 {
                TRUE as i32
            } else {
                0
            }) as i16
        );
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.data[4]) as u16));
        if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) > 19
        {
            crate::gl!(sprite.set_invisible(FALSE as u16));
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        }
        crate::gl!(sprite.data[3] = 2);
    }
}
pub(crate) fn Anim_BackFlipBig(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.callback = Some(BackFlipBig_0));
}
pub(crate) fn BackFlipBig_0(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 -= 1);
    crate::gl!(sprite.y2 += 1);
    if crate::gl!(sprite.x2) <= -16 {
        crate::gl!(sprite.x2 = -16);
        crate::gl!(sprite.y2 = 16);
        crate::gl!(sprite.callback = Some(BackFlipBig_1));
        crate::gl!(sprite.data[2] = 160);
    }
    TryFlipX(sprite);
}
pub(crate) fn BackFlipBig_1(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.data[2] -= 4);
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[2]), 22));
    crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[2]), 22));
    let rotation: u32 = crate::gl!(sprite.data[2]) as u32 - 32;
    HandleSetAffineData(sprite, 256, 256, rotation as u16 * 512);
    if crate::gl!(sprite.data[2]) <= 32 {
        crate::gl!(sprite.callback = Some(BackFlipBig_2));
    }
    TryFlipX(sprite);
}
pub(crate) fn BackFlipBig_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 -= 1);
    crate::gl!(sprite.y2 += 1);
    if crate::gl!(sprite.x2) <= 0 {
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_FrontFlip(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.callback = Some(FrontFlip_0));
}
pub(crate) fn FrontFlip_0(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 += 1);
    crate::gl!(sprite.y2 -= 1);
    if crate::gl!(sprite.x2) > 15 {
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.callback = Some(FrontFlip_1));
    }
    TryFlipX(sprite);
}
pub(crate) fn FrontFlip_1(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.data[2] += 16);
    if crate::gl!(sprite.x2) <= -16 {
        crate::gl!(sprite.x2 = -16);
        crate::gl!(sprite.y2 = 16);
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.callback = Some(FrontFlip_2));
    } else {
        crate::gl!(sprite.x2 -= 2);
        crate::gl!(sprite.y2 += 2);
    }
    HandleSetAffineData(sprite, 256, 256, (crate::gl!(sprite.data[2]) as u16) << 8);
    TryFlipX(sprite);
}
pub(crate) fn FrontFlip_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 += 1);
    crate::gl!(sprite.y2 -= 1);
    if crate::gl!(sprite.x2) >= 0 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_TumblingFrontFlip(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].speed = 2);
    TumblingFrontFlip(sprite);
    crate::gl!(sprite.callback = Some(TumblingFrontFlip));
}
pub(crate) fn TumblingFrontFlip(sprite: &crate::global::Global<Sprite>) {
    if {
        let gl_i0 = crate::gl!(sprite.data[0]);
        crate::gl!(sAnims[gl_i0].delay)
    } != 0
    {
        {
            let gl_v = 1;
            let gl_i1 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i1].delay -= gl_v)
        };
    } else {
        TryFlipX(sprite);
        if crate::gl!(sprite.data[2]) == 0 {
            crate::gl!(sprite.data[2] += 1);
            HandleStartAffineAnim(sprite);
            crate::gl!(
                sprite.data[7] = {
                    let gl_i2 = crate::gl!(sprite.data[0]);
                    crate::gl!(sAnims[gl_i2].speed)
                }
            );
            crate::gl!(sprite.data[3] = -1);
            crate::gl!(sprite.data[4] = -1);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[6] = 0);
        }
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[7]) * 2 * crate::gl!(sprite.data[3]));
        crate::gl!(sprite.y2 += crate::gl!(sprite.data[7]) * crate::gl!(sprite.data[4]));
        crate::gl!(sprite.data[6] += 8);
        if crate::gl!(sprite.x2) <= -16 || crate::gl!(sprite.x2) >= 16 {
            crate::gl!(sprite.x2 = crate::gl!(sprite.data[3]) * 16);
            crate::gl!(sprite.data[3] *= -1);
            crate::gl!(sprite.data[5] += 1);
        } else if crate::gl!(sprite.y2) <= -16 || crate::gl!(sprite.y2) >= 16 {
            crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) * 16);
            crate::gl!(sprite.data[4] *= -1);
            crate::gl!(sprite.data[5] += 1);
        }
        if crate::gl!(sprite.data[5]) > 5 && crate::gl!(sprite.x2) <= 0 {
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.y2 = 0);
            if {
                let gl_i3 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i3].runs)
            } > 1
            {
                {
                    let gl_v = 1;
                    let gl_i4 = crate::gl!(sprite.data[0]);
                    crate::gl!(sAnims[gl_i4].runs -= gl_v)
                };
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.data[6] = 0);
                {
                    let gl_v = 10;
                    let gl_i5 = crate::gl!(sprite.data[0]);
                    crate::gl!(sAnims[gl_i5].delay = gl_v)
                };
            } else {
                ResetSpriteAfterAnim(sprite);
                crate::gl!(sprite.callback = Some(WaitAnimEnd));
            }
        }
        HandleSetAffineData(sprite, 256, 256, (crate::gl!(sprite.data[6]) as u16) << 8);
        TryFlipX(sprite);
    }
}
pub(crate) fn Anim_Figure8(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[6] = 0);
    crate::gl!(sprite.data[7] = 0);
    crate::gl!(sprite.callback = Some(Figure8));
}
pub(crate) fn Figure8(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.data[6] += 4);
    crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[6]), 16));
    crate::gl!(sprite.y2 = -Sin((crate::gl!(sprite.data[6]) * 2) & 0xFF, 8));
    if crate::gl!(sprite.data[6]) > 192 && crate::gl!(sprite.data[7]) == 1 {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.data[7] += 1);
    } else if crate::gl!(sprite.data[6]) > 64 && crate::gl!(sprite.data[7]) == 0 {
        HandleSetAffineData(sprite, -256, 256, 0);
        crate::gl!(sprite.data[7] += 1);
    }
    if crate::gl!(sprite.data[6]) > 255 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_FlashYellow(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[2])
    }) == 1
    {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 0);
    }
    if sYellowFlashData[crate::gl!(sprite.data[6])][1] == 255 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        if crate::gl!(sprite.data[4]) == 1 {
            if sYellowFlashData[crate::gl!(sprite.data[6])][0] != 0 {
                BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 16, 1023);
            } else {
                BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 1023);
            }
            crate::gl!(sprite.data[4] = 0);
        }
        if sYellowFlashData[crate::gl!(sprite.data[6])][1] as i16 == crate::gl!(sprite.data[5]) {
            crate::gl!(sprite.data[4] = 1);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[6] += 1);
        } else {
            crate::gl!(sprite.data[5] += 1);
        }
    }
}
pub(crate) fn SwingConcave(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > {
        let gl_i6 = crate::gl!(sprite.data[0]);
        crate::gl!(sAnims[gl_i6].data)
    } {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.x2 = 0);
        if {
            let gl_i7 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i7].runs)
        } > 1
        {
            {
                let gl_v = 1;
                let gl_i8 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i8].runs -= gl_v)
            };
            crate::gl!(sprite.data[2] = 0);
        } else {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        }
    } else {
        let index: i16 = div_i32(crate::gl!(sprite.data[2]) as i32 * 256, {
            let gl_i9 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i9].data)
        } as i32) as i16;
        crate::gl!(sprite.x2 = -Sin(index, 10));
        HandleSetAffineData(sprite, 256, 256, Sin(index, 3276) as u16);
    }
    crate::gl!(sprite.data[2] += 1);
    TryFlipX(sprite);
}
pub(crate) fn Anim_SwingConcave_FastShort(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].data = 50);
    SwingConcave(sprite);
    crate::gl!(sprite.callback = Some(SwingConcave));
}
pub(crate) fn SwingConvex(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
    }
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > {
        let gl_i10 = crate::gl!(sprite.data[0]);
        crate::gl!(sAnims[gl_i10].data)
    } {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.x2 = 0);
        if {
            let gl_i11 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i11].runs)
        } > 1
        {
            {
                let gl_v = 1;
                let gl_i12 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i12].runs -= gl_v)
            };
            crate::gl!(sprite.data[2] = 0);
        } else {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        }
    } else {
        let index: i16 = div_i32(crate::gl!(sprite.data[2]) as i32 * 256, {
            let gl_i13 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i13].data)
        } as i32) as i16;
        crate::gl!(sprite.x2 = -Sin(index, 10));
        HandleSetAffineData(sprite, 256, 256, (Sin(index, 3276) as u16).wrapping_neg());
    }
    crate::gl!(sprite.data[2] += 1);
    TryFlipX(sprite);
}
pub(crate) fn Anim_SwingConvex_FastShort(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].data = 50);
    SwingConvex(sprite);
    crate::gl!(sprite.callback = Some(SwingConvex));
}
pub(crate) fn Anim_RotateUpSlamDown(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[6] = -((14 * crate::gl!(sprite.centerToCornerVecX) as i32 / 10) as i16));
    crate::gl!(sprite.data[7] = 128);
    crate::gl!(sprite.callback = Some(RotateUpSlamDown_0));
}
pub(crate) fn RotateUpSlamDown_0(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.data[7] -= 1);
    crate::gl!(
        sprite.x2 = crate::gl!(sprite.data[6])
            + Cos(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[6]))
    );
    crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[6])));
    HandleSetAffineData(
        sprite,
        256,
        256,
        (crate::gl!(sprite.data[7]) as u16 - 128) << 8,
    );
    if crate::gl!(sprite.data[7]) <= 120 {
        crate::gl!(sprite.data[7] = 120);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.callback = Some(RotateUpSlamDown_1));
    }
    TryFlipX(sprite);
}
pub(crate) fn RotateUpSlamDown_1(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[3]) == 20 {
        crate::gl!(sprite.callback = Some(RotateUpSlamDown_2));
        crate::gl!(sprite.data[3] = 0);
    }
    crate::gl!(sprite.data[3] += 1);
}
pub(crate) fn RotateUpSlamDown_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.data[7] += 2);
    crate::gl!(
        sprite.x2 = crate::gl!(sprite.data[6])
            + Cos(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[6]))
    );
    crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[6])));
    HandleSetAffineData(
        sprite,
        256,
        256,
        (crate::gl!(sprite.data[7]) as u16 - 128) << 8,
    );
    if crate::gl!(sprite.data[7]) >= 128 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.data[2] = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(Anim_VerticalShake));
    }
    TryFlipX(sprite);
}
pub(crate) fn DeepVerticalSquishBounce(sprite: &crate::global::Global<Sprite>) {
    if {
        let gl_i14 = crate::gl!(sprite.data[0]);
        crate::gl!(sAnims[gl_i14].delay)
    } != 0
    {
        {
            let gl_v = 1;
            let gl_i15 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i15].delay -= gl_v)
        };
    } else {
        if crate::gl!(sprite.data[2]) == 0 {
            HandleStartAffineAnim(sprite);
            crate::gl!(sprite.data[4] = 0);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[2] = 1);
        }
        if crate::gl!(sprite.data[5]) == 0 {
            crate::gl!(sprite.data[7] = Sin(crate::gl!(sprite.data[4]), 256));
            crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[4]), 16));
            crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[4]), 32));
            HandleSetAffineData(
                sprite,
                256 - crate::gl!(sprite.data[6]),
                256 + crate::gl!(sprite.data[7]),
                0,
            );
            if crate::gl!(sprite.data[4]) == 128 {
                crate::gl!(sprite.data[4] = 0);
                crate::gl!(sprite.data[5] = 1);
            }
        } else if crate::gl!(sprite.data[5]) == 1 {
            crate::gl!(sprite.data[7] = Sin(crate::gl!(sprite.data[4]), 32));
            crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[4]), 8));
            crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[4]), 128));
            HandleSetAffineData(
                sprite,
                256 + crate::gl!(sprite.data[6]),
                256 - crate::gl!(sprite.data[7]),
                0,
            );
            if crate::gl!(sprite.data[4]) == 128 {
                if {
                    let gl_i16 = crate::gl!(sprite.data[0]);
                    crate::gl!(sAnims[gl_i16].runs)
                } > 1
                {
                    {
                        let gl_v = 1;
                        let gl_i17 = crate::gl!(sprite.data[0]);
                        crate::gl!(sAnims[gl_i17].runs -= gl_v)
                    };
                    {
                        let gl_v = 10;
                        let gl_i18 = crate::gl!(sprite.data[0]);
                        crate::gl!(sAnims[gl_i18].delay = gl_v)
                    };
                    crate::gl!(sprite.data[4] = 0);
                    crate::gl!(sprite.data[5] = 0);
                } else {
                    HandleSetAffineData(sprite, 256, 256, 0);
                    ResetSpriteAfterAnim(sprite);
                    crate::gl!(sprite.callback = Some(WaitAnimEnd));
                }
            }
        }
        crate::gl!(
            sprite.data[4] += {
                let gl_i19 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i19].rotation)
            }
        );
    }
}
pub(crate) fn Anim_DeepVerticalSquishBounce(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 4);
    DeepVerticalSquishBounce(sprite);
    crate::gl!(sprite.callback = Some(DeepVerticalSquishBounce));
}
pub(crate) fn Anim_HorizontalJumps(sprite: &crate::global::Global<Sprite>) {
    let counter: i32 = crate::gl!(sprite.data[2]) as i32;
    TryFlipX(sprite);
    if counter > 512 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
    } else {
        match crate::gl!(sprite.data[2]) / 128 {
            0 => {
                crate::gl!(sprite.x2 = (-(counter % 128 * 8) / 128) as i16);
            }
            1 => {
                crate::gl!(sprite.x2 = (counter % 128 / 16) as i16 - 8);
            }
            2 => {
                crate::gl!(sprite.x2 = (counter % 128 / 16) as i16);
            }
            3 => {
                crate::gl!(sprite.x2 = (-(counter % 128 * 8) / 128) as i16 + 8);
            }
            _ => {}
        }
        crate::gl!(sprite.y2 = -Sin((counter % 128) as i16, 8));
    }
    crate::gl!(sprite.data[2] += 12);
    TryFlipX(sprite);
}
pub(crate) fn Anim_HorizontalJumpsVerticalStretch(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].data = -1);
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[3] = 0);
    HorizontalJumpsVerticalStretch_0(sprite);
    crate::gl!(sprite.callback = Some(HorizontalJumpsVerticalStretch_0));
}
pub(crate) fn HorizontalJumpsVerticalStretch_0(sprite: &crate::global::Global<Sprite>) {
    if {
        let gl_i20 = crate::gl!(sprite.data[0]);
        crate::gl!(sAnims[gl_i20].delay)
    } != 0
    {
        {
            let gl_v = 1;
            let gl_i21 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i21].delay -= gl_v)
        };
    } else {
        TryFlipX(sprite);
        let counter: i32 = crate::gl!(sprite.data[2]) as i32;
        if crate::gl!(sprite.data[2]) > 128 {
            crate::gl!(sprite.data[2] = 0);
            crate::gl!(sprite.callback = Some(HorizontalJumpsVerticalStretch_1));
        } else {
            let var: i32 = 8 * {
                let gl_i22 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i22].data)
            } as i32;
            crate::gl!(sprite.x2 = (var * (counter % 128) / 128) as i16);
            crate::gl!(sprite.y2 = -Sin((counter % 128) as i16, 8));
            crate::gl!(sprite.data[2] += 12);
        }
        TryFlipX(sprite);
    }
}
pub(crate) fn HorizontalJumpsVerticalStretch_1(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > 48 {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.callback = Some(HorizontalJumpsVerticalStretch_2));
    } else {
        let yScale: i16 = Sin(crate::gl!(sprite.data[4]), 64) + 256;
        if crate::gl!(sprite.data[2]) >= 16 && crate::gl!(sprite.data[2]) <= 31 {
            crate::gl!(sprite.data[3] += 8);
            crate::gl!(
                sprite.x2 -= {
                    let gl_i23 = crate::gl!(sprite.data[0]);
                    crate::gl!(sAnims[gl_i23].data)
                }
            );
        }
        let mut yDelta: i16 = 0;
        if yScale > 256 {
            yDelta = ((256 - yScale as i32) / 8) as i16;
        }
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[3]), 20) - yDelta);
        HandleSetAffineData(sprite, 256 - Sin(crate::gl!(sprite.data[4]), 32), yScale, 0);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[4] += 8);
        crate::gl!(sprite.data[4] &= 0xFF);
    }
    TryFlipX(sprite);
}
pub(crate) fn HorizontalJumpsVerticalStretch_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    let counter: i32 = crate::gl!(sprite.data[2]) as i32;
    if counter > 128 {
        if {
            let gl_i24 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i24].runs)
        } > 1
        {
            {
                let gl_v = 1;
                let gl_i25 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i25].runs -= gl_v)
            };
            {
                let gl_v = 10;
                let gl_i26 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i26].delay = gl_v)
            };
            crate::gl!(sprite.data[3] = 0);
            crate::gl!(sprite.data[2] = 0);
            crate::gl!(sprite.data[4] = 0);
            crate::gl!(sprite.callback = Some(HorizontalJumpsVerticalStretch_0));
        } else {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        }
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
    } else {
        let var: i32 = {
            let gl_i27 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i27].data)
        } as i32;
        crate::gl!(sprite.x2 = (var * (counter % 128 * 8) / 128) as i16 + 8 * -(var as i16));
        crate::gl!(sprite.y2 = -Sin((counter % 128) as i16, 8));
    }
    crate::gl!(sprite.data[2] += 12);
    TryFlipX(sprite);
}
pub(crate) fn RotateToSides(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
    }
    TryFlipX(sprite);
    if crate::gl!(sprite.data[7]) > 254 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        if {
            let gl_i28 = crate::gl!(sprite.data[0]);
            crate::gl!(sAnims[gl_i28].runs)
        } > 1
        {
            {
                let gl_v = 1;
                let gl_i29 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i29].runs -= gl_v)
            };
            crate::gl!(sprite.data[2] = 0);
            crate::gl!(sprite.data[7] = 0);
        } else {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        }
        TryFlipX(sprite);
    } else {
        crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[7]), 16));
        let rotation: u16 = Sin(crate::gl!(sprite.data[7]), 32) as u16;
        HandleSetAffineData(sprite, 256, 256, rotation << 8);
        crate::gl!(
            sprite.data[7] += {
                let gl_i30 = crate::gl!(sprite.data[0]);
                crate::gl!(sAnims[gl_i30].rotation)
            }
        );
        TryFlipX(sprite);
    }
}
pub(crate) fn Anim_RotateToSides_Fast(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 4);
    RotateToSides(sprite);
    crate::gl!(sprite.callback = Some(RotateToSides));
}
pub(crate) fn Anim_RotateUpToSides(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
    }
    TryFlipX(sprite);
    if crate::gl!(sprite.data[7]) > 254 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        TryFlipX(sprite);
    } else {
        crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[7]), 16));
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]) % 128, 16));
        let rotation: u16 = Sin(crate::gl!(sprite.data[7]), 32) as u16;
        HandleSetAffineData(sprite, 256, 256, rotation << 8);
        crate::gl!(sprite.data[7] += 8);
        TryFlipX(sprite);
    }
}
pub(crate) fn Anim_FlickerIncreasing(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0);
    }
    if crate::gl!(sprite.data[2]) == crate::gl!(sprite.data[7]) {
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.set_invisible(FALSE as u16));
    } else {
        crate::gl!(sprite.data[7] += 1);
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if crate::gl!(sprite.data[2]) > 10 {
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    }
}
pub(crate) fn Anim_TipHopForward(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[7] = 0);
    crate::gl!(sprite.callback = Some(TipHopForward_0));
}
pub(crate) fn TipHopForward_0(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[7]) > 31 {
        crate::gl!(sprite.data[7] = 32);
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.callback = Some(TipHopForward_1));
    } else {
        crate::gl!(sprite.data[7] += 4);
    }
    HandleSetAffineData(sprite, 256, 256, (crate::gl!(sprite.data[7]) as u16) << 8);
}
pub(crate) fn TipHopForward_1(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > 512 {
        crate::gl!(sprite.callback = Some(TipHopForward_2));
        crate::gl!(sprite.data[6] = 0);
    } else {
        crate::gl!(sprite.x2 = (-(crate::gl!(sprite.data[2]) as i32 * 16) / 512) as i16);
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[2]) % 128, 4));
        crate::gl!(sprite.data[2] += 12);
    }
    TryFlipX(sprite);
}
pub(crate) fn TipHopForward_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.data[7] -= 2);
    if crate::gl!(sprite.data[7]) < 0 {
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[7]) * 2, 16));
    }
    HandleSetAffineData(sprite, 256, 256, (crate::gl!(sprite.data[7]) as u16) << 8);
    TryFlipX(sprite);
}
pub(crate) fn Anim_PivotShake(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
    }
    TryFlipX(sprite);
    if crate::gl!(sprite.data[7]) > 255 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[7] = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[7] += 16);
        crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[7]) % 128, 8));
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]) % 128, 8));
    }
    let rotation: u16 = Sin(crate::gl!(sprite.data[7]) % 128, 16) as u16;
    HandleSetAffineData(sprite, 256, 256, rotation << 8);
    TryFlipX(sprite);
}
pub(crate) fn Anim_TipAndShake(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[7] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.callback = Some(TipAndShake_0));
}
pub(crate) fn TipAndShake_0(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[7]) > 24 {
        if ({
            crate::gl!(sprite.data[4] += 1);
            crate::gl!(sprite.data[4])
        }) > 4
        {
            crate::gl!(sprite.data[4] = 0);
            crate::gl!(sprite.callback = Some(TipAndShake_1));
        }
    } else {
        crate::gl!(sprite.data[7] += 2);
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]), 8));
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]), 8));
    }
    HandleSetAffineData(
        sprite,
        256,
        256,
        (crate::gl!(sprite.data[7]) as u16).wrapping_neg() << 8,
    );
    TryFlipX(sprite);
}
pub(crate) fn TipAndShake_1(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[7]) > 32 {
        crate::gl!(sprite.data[6] = 1);
        crate::gl!(sprite.callback = Some(TipAndShake_2));
    } else {
        crate::gl!(sprite.data[7] += 2);
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]), 8));
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]), 8));
    }
    HandleSetAffineData(
        sprite,
        256,
        256,
        (crate::gl!(sprite.data[7]) as u16).wrapping_neg() << 8,
    );
    TryFlipX(sprite);
}
pub(crate) fn TipAndShake_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.data[7] += crate::gl!(sprite.data[6]) * 4);
    if crate::gl!(sprite.data[5]) > 9 {
        crate::gl!(sprite.data[7] = 32);
        crate::gl!(sprite.callback = Some(TipAndShake_3));
    }
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]), 8));
    crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]), 8));
    if crate::gl!(sprite.data[7]) <= 28 || crate::gl!(sprite.data[7]) >= 36 {
        crate::gl!(sprite.data[6] *= -1);
        crate::gl!(sprite.data[5] += 1);
    }
    HandleSetAffineData(
        sprite,
        256,
        256,
        (crate::gl!(sprite.data[7]) as u16).wrapping_neg() << 8,
    );
    TryFlipX(sprite);
}
pub(crate) fn TipAndShake_3(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[7]) <= 0 {
        crate::gl!(sprite.data[7] = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[7] -= 2);
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]), 8));
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]), 8));
    }
    HandleSetAffineData(
        sprite,
        256,
        256,
        (crate::gl!(sprite.data[7]) as u16).wrapping_neg() << 8,
    );
    TryFlipX(sprite);
}
pub(crate) fn Anim_VibrateToCorners(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > 40 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
    } else {
        let mut sign: i8 = 0;
        if crate::gl!(sprite.data[2]) as i32 & 1 == 0 {
            sign = 1;
        } else {
            sign = -1;
        }
        if crate::gl!(sprite.data[2]) % 4 / 2 == 0 {
            crate::gl!(
                sprite.x2 = Sin(
                    (crate::gl!(sprite.data[2]) as i32 * 128 / 40 % 256) as i16,
                    16
                ) * sign as i16
            );
            crate::gl!(sprite.y2 = -crate::gl!(sprite.x2));
        } else {
            crate::gl!(
                sprite.x2 = -Sin(
                    (crate::gl!(sprite.data[2]) as i32 * 128 / 40 % 256) as i16,
                    16
                ) * sign as i16
            );
            crate::gl!(sprite.y2 = crate::gl!(sprite.x2));
        }
    }
    crate::gl!(sprite.data[2] += 1);
    TryFlipX(sprite);
}
pub(crate) fn Anim_GrowInStages(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[2] += 1);
    }
    if crate::gl!(sprite.data[6]) > 0 {
        crate::gl!(sprite.data[6] -= 1);
        if crate::gl!(sprite.data[5]) != 3 {
            let mut scale: i16 = (8 * crate::gl!(sprite.data[6]) as i32 / 20) as i16;
            scale = Sin(crate::gl!(sprite.data[7]) - scale, 64);
            HandleSetAffineData(sprite, 256 - scale, 256 - scale, 0);
        }
    } else {
        let mut var: i16 = 0;
        if crate::gl!(sprite.data[5]) == 3 {
            if crate::gl!(sprite.data[7]) > 63 {
                crate::gl!(sprite.data[7] = 64);
                HandleSetAffineData(sprite, 256, 256, 0);
                ResetSpriteAfterAnim(sprite);
                crate::gl!(sprite.callback = Some(WaitAnimEnd));
            }
            var = Cos(crate::gl!(sprite.data[7]), 64);
        } else {
            var = Sin(crate::gl!(sprite.data[7]), 64);
            if crate::gl!(sprite.data[7]) > 63 {
                crate::gl!(sprite.data[5] = 3);
                crate::gl!(sprite.data[6] = 10);
                crate::gl!(sprite.data[7] = 0);
            } else {
                if var > 48 && crate::gl!(sprite.data[5]) == 1 {
                    crate::gl!(sprite.data[5] = 2);
                    crate::gl!(sprite.data[6] = 20);
                } else if var > 16 && crate::gl!(sprite.data[5]) == 0 {
                    crate::gl!(sprite.data[5] = 1);
                    crate::gl!(sprite.data[6] = 20);
                }
            }
        }
        crate::gl!(sprite.data[7] += 2);
        HandleSetAffineData(sprite, 256 - var, 256 - var, 0);
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_VerticalSpring(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
    }
    if crate::gl!(sprite.data[7]) > 512 {
        crate::gl!(sprite.y2 = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[7]) % 256, 8));
        crate::gl!(sprite.data[7] += 8);
        let yScale: i16 = Sin(crate::gl!(sprite.data[7]) % 128, 96);
        HandleSetAffineData(sprite, 256, yScale + 256, 0);
    }
}
pub(crate) fn Anim_VerticalRepeatedSpring(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
    }
    if crate::gl!(sprite.data[7]) > 256 {
        crate::gl!(sprite.y2 = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[7]), 16));
        crate::gl!(sprite.data[7] += 4);
        let yScale: i16 = Sin(crate::gl!(sprite.data[7]) % 64 * 2, 128);
        HandleSetAffineData(sprite, 256, yScale + 256, 0);
    }
}
pub(crate) fn Anim_SpringRising(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.callback = Some(SpringRising_0));
    crate::gl!(sprite.data[7] = 0);
}
pub(crate) fn SpringRising_0(sprite: &crate::global::Global<Sprite>) {
    let mut yScale: i16 = 0;
    crate::gl!(sprite.data[7] += 8);
    if crate::gl!(sprite.data[7]) > 63 {
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.callback = Some(SpringRising_1));
        yScale = Sin(64, 128);
    } else {
        yScale = Sin(crate::gl!(sprite.data[7]), 128);
    }
    HandleSetAffineData(sprite, 256, 256 + yScale, 0);
}
pub(crate) fn SpringRising_1(sprite: &crate::global::Global<Sprite>) {
    let mut yScale: i16 = 0;
    crate::gl!(sprite.data[7] += 4);
    if crate::gl!(sprite.data[7]) > 95 {
        yScale = Cos(0, 128);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] += 1);
    } else {
        let mut sign: i16 = 0;
        let mut index: i16 = 0;
        crate::gl!(
            sprite.y2 = -(crate::gl!(sprite.data[6]) * 4) - Sin(crate::gl!(sprite.data[7]), 8)
        );
        if crate::gl!(sprite.data[7]) > 63 {
            sign = -1;
            index = crate::gl!(sprite.data[7]) - 64;
        } else {
            sign = 1;
            index = 0;
        }
        yScale = Cos(index * 2 + crate::gl!(sprite.data[7]), 128) * sign;
    }
    HandleSetAffineData(sprite, 256, 256 + yScale, 0);
    if crate::gl!(sprite.data[6]) == 3 {
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.callback = Some(SpringRising_2));
    }
}
pub(crate) fn SpringRising_2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[7] += 8);
    let yScale: i16 = Cos(crate::gl!(sprite.data[7]), 128);
    crate::gl!(sprite.y2 = -Cos(crate::gl!(sprite.data[7]), 12));
    if crate::gl!(sprite.data[7]) > 63 {
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.y2 = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
    }
    HandleSetAffineData(sprite, 256, 256 + yScale, 0);
}
fn HorizontalSpring(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[7]) > crate::gl!(sprite.data[5]) {
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        HandleSetAffineData(sprite, 256, 256, 0);
    } else {
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]) % 256, crate::gl!(sprite.data[4])));
        crate::gl!(sprite.data[7] += crate::gl!(sprite.data[6]));
        let xScale: i16 = Sin(crate::gl!(sprite.data[7]) % 128, 96);
        HandleSetAffineData(sprite, 256 + xScale, 256, 0);
    }
}
pub(crate) fn Anim_HorizontalSpring(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 8);
        crate::gl!(sprite.data[5] = 512);
        crate::gl!(sprite.data[4] = 8);
    }
    HorizontalSpring(sprite);
}
fn HorizontalRepeatedSpring(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[7]) > crate::gl!(sprite.data[5]) {
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        HandleSetAffineData(sprite, 256, 256, 0);
    } else {
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]) % 256, crate::gl!(sprite.data[4])));
        crate::gl!(sprite.data[7] += crate::gl!(sprite.data[6]));
        let xScale: i16 = Sin(crate::gl!(sprite.data[7]) % 64 * 2, 128);
        HandleSetAffineData(sprite, 256 + xScale, 256, 0);
    }
}
pub(crate) fn Anim_HorizontalRepeatedSpring_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 4);
        crate::gl!(sprite.data[5] = 256);
        crate::gl!(sprite.data[4] = 16);
    }
    HorizontalRepeatedSpring(sprite);
}
pub(crate) fn Anim_HorizontalSlideShrink(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
    }
    if crate::gl!(sprite.data[7]) > 512 {
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]) % 256, 8));
        crate::gl!(sprite.data[7] += 8);
        let scale: i16 = Sin(crate::gl!(sprite.data[7]) % 128, 96);
        HandleSetAffineData(sprite, 256 + scale, 256 + scale, 0);
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_LungeGrow(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
    }
    if crate::gl!(sprite.data[7]) > 512 {
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[7]) % 256 / 2, 16));
        crate::gl!(sprite.data[7] += 8);
        let scale: i16 = -Sin(crate::gl!(sprite.data[7]) % 256 / 2, 64);
        HandleSetAffineData(sprite, 256 + scale, 256 + scale, 0);
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_CircleIntoBackground(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
    }
    if crate::gl!(sprite.data[7]) > 512 {
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[7]) % 256, 8));
        crate::gl!(sprite.data[7] += 8);
        let scale: i16 = Sin(crate::gl!(sprite.data[7]) % 256 / 2, 96);
        HandleSetAffineData(sprite, 256 + scale, 256 + scale, 0);
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_RapidHorizontalHops(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > 2048 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.data[6] = 0);
    } else {
        let caseVar: i16 = crate::gl!(sprite.data[2]) / 512 % 4;
        match caseVar {
            0 => {
                crate::gl!(
                    sprite.x2 = (-((crate::gl!(sprite.data[2]) % 512) as i32 * 16) / 512) as i16
                );
            }
            1 => {
                crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) % 512 / 32 - 16);
            }
            2 => {
                crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) % 512 / 32);
            }
            3 => {
                crate::gl!(
                    sprite.x2 =
                        (-((crate::gl!(sprite.data[2]) % 512) as i32 * 16) / 512) as i16 + 16
                );
            }
            _ => {}
        }
        crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[2]) % 128, 4));
        crate::gl!(sprite.data[2] += 24);
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_FourPetal(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[7] = 64);
        crate::gl!(sprite.data[2] += 1);
    }
    crate::gl!(sprite.data[7] += 8);
    if crate::gl!(sprite.data[6]) == 4 {
        if crate::gl!(sprite.data[7]) > 63 {
            crate::gl!(sprite.data[7] = 0);
            crate::gl!(sprite.data[6] += 1);
        }
    } else {
        if crate::gl!(sprite.data[7]) > 127 {
            crate::gl!(sprite.data[7] = 0);
            crate::gl!(sprite.data[6] += 1);
        }
    }
    match crate::gl!(sprite.data[6]) {
        1 => {
            crate::gl!(sprite.x2 = -Cos(crate::gl!(sprite.data[7]), 8));
            crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[7]), 8) - 8);
        }
        2 => {
            crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]) + 128, 8) + 8);
            crate::gl!(sprite.y2 = -Cos(crate::gl!(sprite.data[7]), 8));
        }
        3 => {
            crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[7]), 8));
            crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[7]) + 128, 8) + 8);
        }
        0 | 4 => {
            crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]), 8) - 8);
            crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[7]), 8));
        }
        _ => {
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.y2 = 0);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        }
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_VerticalSquishBounce_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 32);
    VerticalSquishBounce(sprite);
    crate::gl!(sprite.callback = Some(VerticalSquishBounce));
}
pub(crate) fn Anim_HorizontalSlide_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 80);
    HorizontalSlide(sprite);
    crate::gl!(sprite.callback = Some(HorizontalSlide));
}
pub(crate) fn Anim_VerticalSlide_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 80);
    VerticalSlide(sprite);
    crate::gl!(sprite.callback = Some(VerticalSlide));
}
pub(crate) fn Anim_BounceRotateToSides_Small(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 2048);
    crate::gl!(sAnims[id].data = crate::gl!(sprite.data[6]));
    BounceRotateToSides(sprite);
    crate::gl!(sprite.callback = Some(BounceRotateToSides));
}
pub(crate) fn Anim_BounceRotateToSides_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[6] = 1);
    Anim_BounceRotateToSides(sprite);
}
pub(crate) fn Anim_BounceRotateToSides_SmallSlow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[6] = 1);
    Anim_BounceRotateToSides_Small(sprite);
}
pub(crate) fn Anim_ZigzagSlow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[0] = 0);
    }
    if crate::gl!(sprite.data[0]) <= 0 {
        Zigzag(sprite);
        crate::gl!(sprite.data[0] = 1);
    } else {
        crate::gl!(sprite.data[0] -= 1);
    }
}
pub(crate) fn Anim_HorizontalShake_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 30);
    crate::gl!(sprite.data[7] = 3);
    HorizontalShake(sprite);
    crate::gl!(sprite.callback = Some(HorizontalShake));
}
pub(crate) fn Anim_VertialShake_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 30);
    VerticalShake(sprite);
    crate::gl!(sprite.callback = Some(VerticalShake));
}
pub(crate) fn Anim_Twist_Twice(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 1024);
    crate::gl!(sAnims[id].delay = 0);
    crate::gl!(sAnims[id].runs = 2);
    Twist(sprite);
    crate::gl!(sprite.callback = Some(Twist));
}
pub(crate) fn Anim_CircleCounterclockwise_Slow(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 512);
    crate::gl!(sAnims[id].data = 3);
    crate::gl!(sAnims[id].speed = 12);
    CircleCounterclockwise(sprite);
    crate::gl!(sprite.callback = Some(CircleCounterclockwise));
}
pub(crate) fn Anim_VerticalShakeTwice_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 24);
    VerticalShakeTwice(sprite);
    crate::gl!(sprite.callback = Some(VerticalShakeTwice));
}
pub(crate) fn Anim_VerticalSlideWobble_Small(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 5);
    VerticalSlideWobble(sprite);
    crate::gl!(sprite.callback = Some(VerticalSlideWobble));
}
pub(crate) fn Anim_VerticalJumps_Small(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 3);
    VerticalJumps(sprite);
    crate::gl!(sprite.callback = Some(VerticalJumps));
}
pub(crate) fn Anim_Spin(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].delay = 60);
    crate::gl!(sAnims[id].data = 30);
    Spin(sprite);
    crate::gl!(sprite.callback = Some(Spin));
}
pub(crate) fn Anim_TumblingFrontFlip_Twice(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].speed = 1);
    crate::gl!(sAnims[id].runs = 2);
    TumblingFrontFlip(sprite);
    crate::gl!(sprite.callback = Some(TumblingFrontFlip));
}
pub(crate) fn Anim_DeepVerticalSquishBounce_Twice(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 4);
    crate::gl!(sAnims[id].runs = 2);
    DeepVerticalSquishBounce(sprite);
    crate::gl!(sprite.callback = Some(DeepVerticalSquishBounce));
}
pub(crate) fn Anim_HorizontalJumpsVerticalStretch_Twice(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].data = 1);
    crate::gl!(sAnims[id].runs = 2);
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[3] = 0);
    HorizontalJumpsVerticalStretch_0(sprite);
    crate::gl!(sprite.callback = Some(HorizontalJumpsVerticalStretch_0));
}
pub(crate) fn Anim_RotateToSides(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 2);
    RotateToSides(sprite);
    crate::gl!(sprite.callback = Some(RotateToSides));
}
pub(crate) fn Anim_RotateToSides_Twice(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 4);
    crate::gl!(sAnims[id].runs = 2);
    RotateToSides(sprite);
    crate::gl!(sprite.callback = Some(RotateToSides));
}
pub(crate) fn Anim_SwingConcave(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].data = 100);
    SwingConcave(sprite);
    crate::gl!(sprite.callback = Some(SwingConcave));
}
pub(crate) fn Anim_SwingConcave_Fast(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].data = 50);
    crate::gl!(sAnims[id].runs = 2);
    SwingConcave(sprite);
    crate::gl!(sprite.callback = Some(SwingConcave));
}
pub(crate) fn Anim_SwingConvex(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].data = 100);
    SwingConvex(sprite);
    crate::gl!(sprite.callback = Some(SwingConvex));
}
pub(crate) fn Anim_SwingConvex_Fast(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].data = 50);
    crate::gl!(sAnims[id].runs = 2);
    SwingConvex(sprite);
    crate::gl!(sprite.callback = Some(SwingConvex));
}
pub(crate) fn VerticalShakeBack(sprite: &crate::global::Global<Sprite>) {
    let counter: i32 = crate::gl!(sprite.data[2]) as i32;
    if counter > 2304 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.y2 = 0);
    } else {
        crate::gl!(
            sprite.y2 = Sin(((counter + 192) % 256) as i16, crate::gl!(sprite.data[7]))
                + crate::gl!(sprite.data[7])
        );
    }
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
}
pub(crate) fn Anim_VerticalShakeBack(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 60);
    crate::gl!(sprite.data[7] = 3);
    VerticalShakeBack(sprite);
    crate::gl!(sprite.callback = Some(VerticalShakeBack));
}
pub(crate) fn Anim_VerticalShakeBack_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 30);
    crate::gl!(sprite.data[7] = 3);
    VerticalShakeBack(sprite);
    crate::gl!(sprite.callback = Some(VerticalShakeBack));
}
pub(crate) fn Anim_VerticalShakeHorizontalSlide_Slow(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > 2048 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.data[6] = 0);
    } else {
        let divCase: i16 = crate::gl!(sprite.data[2]) / 512 % 4;
        match divCase {
            0 => {
                crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) % 512 / 32);
            }
            2 => {
                crate::gl!(
                    sprite.x2 = (-((crate::gl!(sprite.data[2]) % 512) as i32 * 16) / 512) as i16
                );
            }
            1 => {
                crate::gl!(
                    sprite.x2 =
                        (-((crate::gl!(sprite.data[2]) % 512) as i32 * 16) / 512) as i16 + 16
                );
            }
            3 => {
                crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) % 512 / 32 - 16);
            }
            _ => {}
        }
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[2]) % 128, 4));
        crate::gl!(sprite.data[2] += 24);
    }
    TryFlipX(sprite);
}
fn VerticalStretchBothEnds(sprite: &crate::global::Global<Sprite>) {
    let mut index1: i16 = 0;
    let mut index2: i16 = 0;
    if crate::gl!(sprite.data[5]) > crate::gl!(sprite.data[6]) {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[5] = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        if crate::gl!(sprite.data[4]) <= 1 {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        } else {
            crate::gl!(sprite.data[4] -= 1);
            crate::gl!(sprite.data[7] = 0);
        }
    } else {
        let mut xScale: i16 = 0;
        index2 = div_i32(
            crate::gl!(sprite.data[5]) as i32 * 128,
            crate::gl!(sprite.data[6]) as i32,
        ) as i16;
        let cmpVal1: u8 = (crate::gl!(sprite.data[6]) / 4) as u8;
        let cmpVal2: u8 = cmpVal1 * 3;
        if crate::gl!(sprite.data[5]) >= cmpVal1 as i16
            && crate::gl!(sprite.data[5]) < cmpVal2 as i16
        {
            crate::gl!(sprite.data[7] += 51);
            index1 = crate::gl!(sprite.data[7]) & 0xFF;
        }
        if crate::gl!(sprite.data[sDontFlip]) == 0 {
            xScale = -256 - Sin(index2, 16);
        } else {
            xScale = 256 + Sin(index2, 16);
        }
        let amplitude: u8 = crate::gl!(sprite.data[3]) as u8;
        let yScale: i16 =
            256 - Sin(index2, amplitude as i16) - Sin(index1, (amplitude as i32 / 5) as i16);
        SetAffineData(sprite, xScale, yScale, 0);
        crate::gl!(sprite.data[5] += 1);
    }
}
pub(crate) fn Anim_VerticalStretchBothEnds_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[6] = 40);
        crate::gl!(sprite.data[3] = 40);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[7] = 0);
    }
    VerticalStretchBothEnds(sprite);
}
fn HorizontalStretchFar(sprite: &crate::global::Global<Sprite>) {
    let mut index1: i16 = 0;
    let mut index2: i16 = 0;
    if crate::gl!(sprite.data[5]) > crate::gl!(sprite.data[6]) {
        crate::gl!(sprite.data[5] = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        if crate::gl!(sprite.data[4]) <= 1 {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        } else {
            crate::gl!(sprite.data[4] -= 1);
            crate::gl!(sprite.data[7] = 0);
        }
    } else {
        let mut xScale: i16 = 0;
        index2 = div_i32(
            crate::gl!(sprite.data[5]) as i32 * 128,
            crate::gl!(sprite.data[6]) as i32,
        ) as i16;
        let cmpVal1: u8 = (crate::gl!(sprite.data[6]) / 4) as u8;
        let cmpVal2: u8 = cmpVal1 * 3;
        if crate::gl!(sprite.data[5]) >= cmpVal1 as i16
            && crate::gl!(sprite.data[5]) < cmpVal2 as i16
        {
            crate::gl!(sprite.data[7] += 51);
            index1 = crate::gl!(sprite.data[7]) & 0xFF;
        }
        let amplitude: u8 = crate::gl!(sprite.data[3]) as u8;
        if crate::gl!(sprite.data[sDontFlip]) == 0 {
            xScale = -256
                + Sin(index2, amplitude as i16)
                + Sin(index1, (amplitude as i32 / 5) as i16 * 2);
        } else {
            xScale = 256
                - Sin(index2, amplitude as i16)
                - Sin(index1, (amplitude as i32 / 5) as i16 * 2);
        }
        SetAffineData(sprite, xScale, 256, 0);
        crate::gl!(sprite.data[5] += 1);
    }
}
pub(crate) fn Anim_HorizontalStretchFar_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[6] = 40);
        crate::gl!(sprite.data[3] = 40);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[7] = 0);
    }
    HorizontalStretchFar(sprite);
}
pub(crate) fn VerticalShakeLowTwice(sprite: &crate::global::Global<Sprite>) {
    let var8: u8 = crate::gl!(sprite.data[2]) as u8;
    let var9: u8 = crate::gl!(sprite.data[6]) as u8;
    let mut var5: u8 = sVerticalShakeData[crate::gl!(sprite.data[5])][0];
    if var5 != 255 {
        var5 = crate::gl!(sprite.data[7]) as u8;
    }
    let var6: u8 = sVerticalShakeData[crate::gl!(sprite.data[5])][1];
    let mut var7: u8 = 0;
    if sVerticalShakeData[crate::gl!(sprite.data[5])][0] != 254 {
        var7 = div_i32((var6 as i32 - var9 as i32) * var5 as i32, var6 as i32) as u8;
    } else {
        var7 = 0;
    }
    if var5 == 255 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.y2 = 0);
    } else {
        crate::gl!(sprite.y2 = Sin(((var8 as i32 + 192) % 256) as i16, var7 as i16) + var7 as i16);
        if var9 == var6 {
            crate::gl!(sprite.data[5] += 1);
            crate::gl!(sprite.data[6] = 0);
        } else {
            crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
            crate::gl!(sprite.data[6] += 1);
        }
    }
}
pub(crate) fn Anim_VerticalShakeLowTwice(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 40);
    crate::gl!(sprite.data[7] = 6);
    VerticalShakeLowTwice(sprite);
    crate::gl!(sprite.callback = Some(VerticalShakeLowTwice));
}
pub(crate) fn Anim_HorizontalShake_Fast(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 70);
    crate::gl!(sprite.data[7] = 6);
    HorizontalShake(sprite);
    crate::gl!(sprite.callback = Some(HorizontalShake));
}
pub(crate) fn Anim_HorizontalSlide_Fast(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 20);
    HorizontalSlide(sprite);
    crate::gl!(sprite.callback = Some(HorizontalSlide));
}
pub(crate) fn Anim_HorizontalVibrate_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) > 40 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
    } else {
        let mut sign: i8 = 0;
        if crate::gl!(sprite.data[2]) as i32 & 1 == 0 {
            sign = 1;
        } else {
            sign = -1;
        }
        crate::gl!(
            sprite.x2 = Sin(
                (crate::gl!(sprite.data[2]) as i32 * 128 / 40 % 256) as i16,
                9
            ) * sign as i16
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_HorizontalVibrate_Fastest(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) > 40 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.x2 = 0);
    } else {
        let mut sign: i8 = 0;
        if crate::gl!(sprite.data[2]) as i32 & 1 == 0 {
            sign = 1;
        } else {
            sign = -1;
        }
        crate::gl!(
            sprite.x2 = Sin(
                (crate::gl!(sprite.data[2]) as i32 * 128 / 40 % 256) as i16,
                12
            ) * sign as i16
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_VerticalShakeBack_Fast(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 70);
    crate::gl!(sprite.data[7] = 6);
    VerticalShakeBack(sprite);
    crate::gl!(sprite.callback = Some(VerticalShakeBack));
}
pub(crate) fn Anim_VerticalShakeLowTwice_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 24);
    crate::gl!(sprite.data[7] = 6);
    VerticalShakeLowTwice(sprite);
    crate::gl!(sprite.callback = Some(VerticalShakeLowTwice));
}
pub(crate) fn Anim_VerticalShakeLowTwice_Fast(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 56);
    crate::gl!(sprite.data[7] = 9);
    VerticalShakeLowTwice(sprite);
    crate::gl!(sprite.callback = Some(VerticalShakeLowTwice));
}
pub(crate) fn Anim_CircleCounterclockwise_Long(sprite: &crate::global::Global<Sprite>) {
    let id: u8 = ({
        crate::gl!(sprite.data[0] = AddNewAnim() as i16);
        crate::gl!(sprite.data[0])
    }) as u8;
    crate::gl!(sAnims[id].rotation = 1024);
    crate::gl!(sAnims[id].data = 6);
    crate::gl!(sAnims[id].speed = 24);
    CircleCounterclockwise(sprite);
    crate::gl!(sprite.callback = Some(CircleCounterclockwise));
}
fn GrowStutter(sprite: &crate::global::Global<Sprite>) {
    let mut index1: i16 = 0;
    let mut index2: i16 = 0;
    if crate::gl!(sprite.data[5]) > crate::gl!(sprite.data[6]) {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[5] = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        if crate::gl!(sprite.data[4]) <= 1 {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        } else {
            crate::gl!(sprite.data[4] -= 1);
            crate::gl!(sprite.data[7] = 0);
        }
    } else {
        let mut xScale: i16 = 0;
        index2 = div_i32(
            crate::gl!(sprite.data[5]) as i32 * 128,
            crate::gl!(sprite.data[6]) as i32,
        ) as i16;
        let cmpVal1: u8 = (crate::gl!(sprite.data[6]) / 4) as u8;
        let cmpVal2: u8 = cmpVal1 * 3;
        if crate::gl!(sprite.data[5]) >= cmpVal1 as i16
            && crate::gl!(sprite.data[5]) < cmpVal2 as i16
        {
            crate::gl!(sprite.data[7] += 51);
            index1 = crate::gl!(sprite.data[7]) & 0xFF;
        }
        let amplitude: u8 = crate::gl!(sprite.data[3]) as u8;
        if crate::gl!(sprite.data[sDontFlip]) == 0 {
            xScale = Sin(index2, amplitude as i16)
                + (Sin(index1, (amplitude as i32 / 5) as i16 * 2) - 256);
        } else {
            xScale = 256
                - Sin(index1, (amplitude as i32 / 5) as i16 * 2)
                - Sin(index2, amplitude as i16);
        }
        let yScale: i16 =
            256 - Sin(index1, (amplitude as i32 / 5) as i16) - Sin(index2, amplitude as i16);
        SetAffineData(sprite, xScale, yScale, 0);
        crate::gl!(sprite.data[5] += 1);
    }
}
pub(crate) fn Anim_GrowStutter_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[6] = 40);
        crate::gl!(sprite.data[3] = 40);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[7] = 0);
    }
    GrowStutter(sprite);
}
pub(crate) fn Anim_VerticalShakeHorizontalSlide(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > 2048 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.data[6] = 0);
    } else {
        let divCase: i16 = crate::gl!(sprite.data[2]) / 512 % 4;
        match divCase {
            0 => {
                crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) % 512 / 32);
            }
            2 => {
                crate::gl!(
                    sprite.x2 = (-((crate::gl!(sprite.data[2]) % 512) as i32 * 16) / 512) as i16
                );
            }
            1 => {
                crate::gl!(
                    sprite.x2 =
                        (-((crate::gl!(sprite.data[2]) % 512) as i32 * 16) / 512) as i16 + 16
                );
            }
            3 => {
                crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) % 512 / 32 - 16);
            }
            _ => {}
        }
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[2]) % 128, 4));
        crate::gl!(sprite.data[2] += 48);
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_VerticalShakeHorizontalSlide_Fast(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) > 2048 {
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
        crate::gl!(sprite.data[6] = 0);
    } else {
        let divCase: i16 = crate::gl!(sprite.data[2]) / 512 % 4;
        match divCase {
            0 => {
                crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) % 512 / 32);
            }
            2 => {
                crate::gl!(
                    sprite.x2 = (-((crate::gl!(sprite.data[2]) % 512) as i32 * 16) / 512) as i16
                );
            }
            1 => {
                crate::gl!(
                    sprite.x2 =
                        (-((crate::gl!(sprite.data[2]) % 512) as i32 * 16) / 512) as i16 + 16
                );
            }
            3 => {
                crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) % 512 / 32 - 16);
            }
            _ => {}
        }
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[2]) % 96, 4));
        crate::gl!(sprite.data[2] += 64);
    }
    TryFlipX(sprite);
}
pub(crate) fn TriangleDown(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[3] = 0);
    }
    if div_i32(
        sTriangleDownData[crate::gl!(sprite.data[3])][2] as i32,
        crate::gl!(sprite.data[5]) as i32,
    ) == crate::gl!(sprite.data[2]) as i32
    {
        crate::gl!(sprite.data[3] += 1);
        crate::gl!(sprite.data[2] = 0);
    }
    if div_i32(
        sTriangleDownData[crate::gl!(sprite.data[3])][2] as i32,
        crate::gl!(sprite.data[5]) as i32,
    ) == 0
    {
        if ({
            crate::gl!(sprite.data[6] -= 1);
            crate::gl!(sprite.data[6])
        }) == 0
        {
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        } else {
            crate::gl!(sprite.data[2] = 0);
        }
    } else {
        let amplitude: i32 = crate::gl!(sprite.data[5]) as i32;
        crate::gl!(
            sprite.x2 += sTriangleDownData[crate::gl!(sprite.data[3])][0] as i16 * amplitude as i16
        );
        crate::gl!(
            sprite.y2 += sTriangleDownData[crate::gl!(sprite.data[3])][1] as i16
                * crate::gl!(sprite.data[5])
        );
        crate::gl!(sprite.data[2] += 1);
        TryFlipX(sprite);
    }
}
pub(crate) fn Anim_TriangleDown_Slow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[5] = 1);
    crate::gl!(sprite.data[6] = 1);
    TriangleDown(sprite);
    crate::gl!(sprite.callback = Some(TriangleDown));
}
pub(crate) fn Anim_TriangleDown(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[5] = 2);
    crate::gl!(sprite.data[6] = 1);
    TriangleDown(sprite);
    crate::gl!(sprite.callback = Some(TriangleDown));
}
pub(crate) fn Anim_TriangleDown_Fast(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[5] = 2);
    crate::gl!(sprite.data[6] = 2);
    TriangleDown(sprite);
    crate::gl!(sprite.callback = Some(TriangleDown));
}
fn Grow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[7]) > 255 {
        if crate::gl!(sprite.data[5]) <= 1 {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
            HandleSetAffineData(sprite, 256, 256, 0);
        } else {
            crate::gl!(sprite.data[5] -= 1);
            crate::gl!(sprite.data[7] = 0);
        }
    } else {
        crate::gl!(sprite.data[7] += crate::gl!(sprite.data[6]));
        if crate::gl!(sprite.data[7]) > 256 {
            crate::gl!(sprite.data[7] = 256);
        }
        let scale: i16 = Sin(crate::gl!(sprite.data[7]) / 2, 64);
        HandleSetAffineData(sprite, 256 - scale, 256 - scale, 0);
    }
}
pub(crate) fn Anim_Grow(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 4);
        crate::gl!(sprite.data[5] = 1);
    }
    Grow(sprite);
    TryFlipX(sprite);
}
pub(crate) fn Anim_Grow_Twice(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 8);
        crate::gl!(sprite.data[5] = 2);
    }
    Grow(sprite);
    TryFlipX(sprite);
}
pub(crate) fn Anim_HorizontalSpring_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 8);
        crate::gl!(sprite.data[5] = 512);
        crate::gl!(sprite.data[4] = 16);
    }
    HorizontalSpring(sprite);
}
pub(crate) fn Anim_HorizontalSpring_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 4);
        crate::gl!(sprite.data[5] = 256);
        crate::gl!(sprite.data[4] = 16);
    }
    HorizontalSpring(sprite);
}
pub(crate) fn Anim_HorizontalRepeatedSpring_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 8);
        crate::gl!(sprite.data[5] = 512);
        crate::gl!(sprite.data[4] = 16);
    }
    HorizontalRepeatedSpring(sprite);
}
pub(crate) fn Anim_HorizontalRepeatedSpring(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[6] = 8);
        crate::gl!(sprite.data[5] = 512);
        crate::gl!(sprite.data[4] = 8);
    }
    HorizontalRepeatedSpring(sprite);
}
pub(crate) fn Anim_ShrinkGrow_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[7] = 5);
        crate::gl!(sprite.data[6] = 8);
    }
    ShrinkGrow(sprite);
}
pub(crate) fn Anim_ShrinkGrow_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[7] = 3);
        crate::gl!(sprite.data[6] = 4);
    }
    ShrinkGrow(sprite);
}
pub(crate) fn Anim_VerticalStretchBothEnds(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[6] = 30);
        crate::gl!(sprite.data[3] = 60);
        crate::gl!(sprite.data[7] = 0);
    }
    VerticalStretchBothEnds(sprite);
}
pub(crate) fn Anim_VerticalStretchBothEnds_Twice(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 2);
        crate::gl!(sprite.data[6] = 20);
        crate::gl!(sprite.data[3] = 70);
        crate::gl!(sprite.data[7] = 0);
    }
    VerticalStretchBothEnds(sprite);
}
pub(crate) fn Anim_HorizontalStretchFar_Twice(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 2);
        crate::gl!(sprite.data[6] = 20);
        crate::gl!(sprite.data[3] = 70);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[7] = 0);
    }
    HorizontalStretchFar(sprite);
}
pub(crate) fn Anim_HorizontalStretchFar(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[6] = 30);
        crate::gl!(sprite.data[3] = 60);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[7] = 0);
    }
    HorizontalStretchFar(sprite);
}
pub(crate) fn Anim_GrowStutter_Twice(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 2);
        crate::gl!(sprite.data[6] = 20);
        crate::gl!(sprite.data[3] = 70);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[7] = 0);
    }
    GrowStutter(sprite);
}
pub(crate) fn Anim_GrowStutter(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[6] = 30);
        crate::gl!(sprite.data[3] = 60);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[7] = 0);
    }
    GrowStutter(sprite);
}
fn ConcaveArc(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[7]) > 255 {
        if crate::gl!(sprite.data[6]) <= 1 {
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.y2 = 0);
        } else {
            crate::gl!(sprite.data[7] %= 256);
            crate::gl!(sprite.data[6] -= 1);
        }
    } else {
        crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[5])));
        crate::gl!(
            sprite.y2 = Sin(
                ((crate::gl!(sprite.data[7]) as i32 + 192) % 256) as i16,
                crate::gl!(sprite.data[4]),
            )
        );
        if crate::gl!(sprite.y2) > 0 {
            crate::gl!(sprite.y2 *= -1);
        }
        crate::gl!(sprite.y2 += crate::gl!(sprite.data[4]));
        crate::gl!(sprite.data[7] += crate::gl!(sprite.data[3]));
    }
}
pub(crate) fn Anim_ConcaveArcLarge_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 12);
        crate::gl!(sprite.data[4] = 12);
        crate::gl!(sprite.data[3] = 4);
    }
    ConcaveArc(sprite);
}
pub(crate) fn Anim_ConcaveArcLarge(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 12);
        crate::gl!(sprite.data[4] = 12);
        crate::gl!(sprite.data[3] = 6);
    }
    ConcaveArc(sprite);
}
pub(crate) fn Anim_ConcaveArcLarge_Twice(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 2);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 12);
        crate::gl!(sprite.data[4] = 12);
        crate::gl!(sprite.data[3] = 8);
    }
    ConcaveArc(sprite);
}
fn ConvexDoubleArc(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[7]) > 256 {
        if crate::gl!(sprite.data[6]) <= crate::gl!(sprite.data[4]) {
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
        } else {
            crate::gl!(sprite.data[4] += 1);
            crate::gl!(sprite.data[7] = 0);
        }
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
    } else {
        if crate::gl!(sprite.data[7]) > 159 {
            if crate::gl!(sprite.data[7]) > 256 {
                crate::gl!(sprite.data[7] = 256);
            }
            crate::gl!(sprite.y2 = -Sin(crate::gl!(sprite.data[7]) % 256, 8));
        } else if crate::gl!(sprite.data[7]) > 95 {
            crate::gl!(sprite.y2 = Sin(96, 6) - Sin((crate::gl!(sprite.data[7]) - 96) * 2, 4));
        } else {
            crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[7]), 6));
        }
        let mut posX: i16 = -Sin(crate::gl!(sprite.data[7]) / 2, crate::gl!(sprite.data[5]));
        if crate::gl!(sprite.data[4]) % 2 == 0 {
            posX *= -1;
        }
        crate::gl!(sprite.x2 = posX);
        crate::gl!(sprite.data[7] += crate::gl!(sprite.data[3]));
    }
}
pub(crate) fn Anim_ConvexDoubleArc_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 2);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 16);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 4);
    }
    ConvexDoubleArc(sprite);
}
pub(crate) fn Anim_ConvexDoubleArc(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 2);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 16);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 6);
    }
    ConvexDoubleArc(sprite);
}
pub(crate) fn Anim_ConvexDoubleArc_Twice(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 3);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 16);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 8);
    }
    ConvexDoubleArc(sprite);
}
pub(crate) fn Anim_ConcaveArcSmall_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 4);
        crate::gl!(sprite.data[4] = 6);
        crate::gl!(sprite.data[3] = 4);
    }
    ConcaveArc(sprite);
}
pub(crate) fn Anim_ConcaveArcSmall(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 1);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 4);
        crate::gl!(sprite.data[4] = 6);
        crate::gl!(sprite.data[3] = 6);
    }
    ConcaveArc(sprite);
}
pub(crate) fn Anim_ConcaveArcSmall_Twice(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[2] = 1);
        crate::gl!(sprite.data[6] = 2);
        crate::gl!(sprite.data[7] = 0);
        crate::gl!(sprite.data[5] = 4);
        crate::gl!(sprite.data[4] = 6);
        crate::gl!(sprite.data[3] = 8);
    }
    ConcaveArc(sprite);
}
fn SetHorizontalDip(sprite: &crate::global::Global<Sprite>) {
    let index: u16 = Sin(
        div_i32(
            crate::gl!(sprite.data[2]) as i32 * 128,
            crate::gl!(sprite.data[7]) as i32,
        ) as i16,
        crate::gl!(sprite.data[5]),
    ) as u16;
    crate::gl!(sprite.data[6] = -((index as i16) << 8));
    SetPosForRotation(sprite, index, crate::gl!(sprite.data[4]), 0);
    HandleSetAffineData(sprite, 256, 256, crate::gl!(sprite.data[6]) as u16);
}
pub(crate) fn Anim_HorizontalDip(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[7] = 60);
        crate::gl!(sprite.data[5] = 8);
        crate::gl!(sprite.data[4] = -32);
        crate::gl!(sprite.data[3] = 1);
        crate::gl!(sprite.data[0] = 0);
    }
    if crate::gl!(sprite.data[2]) > crate::gl!(sprite.data[7]) {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[0] += 1);
        if crate::gl!(sprite.data[3]) <= crate::gl!(sprite.data[0]) {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
            return;
        } else {
            crate::gl!(sprite.data[2] = 0);
        }
    } else {
        SetHorizontalDip(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_HorizontalDip_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[7] = 90);
        crate::gl!(sprite.data[5] = 8);
        crate::gl!(sprite.data[4] = -32);
        crate::gl!(sprite.data[3] = 1);
        crate::gl!(sprite.data[0] = 0);
    }
    if crate::gl!(sprite.data[2]) > crate::gl!(sprite.data[7]) {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[0] += 1);
        if crate::gl!(sprite.data[3]) <= crate::gl!(sprite.data[0]) {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
            return;
        } else {
            crate::gl!(sprite.data[2] = 0);
        }
    } else {
        SetHorizontalDip(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_HorizontalDip_Twice(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.data[7] = 30);
        crate::gl!(sprite.data[5] = 8);
        crate::gl!(sprite.data[4] = -32);
        crate::gl!(sprite.data[3] = 2);
        crate::gl!(sprite.data[0] = 0);
    }
    if crate::gl!(sprite.data[2]) > crate::gl!(sprite.data[7]) {
        HandleSetAffineData(sprite, 256, 256, 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[0] += 1);
        if crate::gl!(sprite.data[3]) <= crate::gl!(sprite.data[0]) {
            ResetSpriteAfterAnim(sprite);
            crate::gl!(sprite.callback = Some(WaitAnimEnd));
            return;
        } else {
            crate::gl!(sprite.data[2] = 0);
        }
    } else {
        SetHorizontalDip(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
fn ShrinkGrowVibrate(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) > crate::gl!(sprite.data[7]) {
        crate::gl!(sprite.y2 = 0);
        HandleSetAffineData(sprite, 256, 256, 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        let mut sinY: i8 = 0;
        let index: i16 = (div_i32(
            rem_i32(
                crate::gl!(sprite.data[2]) as i32,
                crate::gl!(sprite.data[6]) as i32,
            ) as u16 as i32
                * 256,
            crate::gl!(sprite.data[6]) as i32,
        ) % 256) as i16;
        if crate::gl!(sprite.data[2]) % 2 == 0 {
            crate::gl!(sprite.data[4] = Sin(index, 32) + 256);
            crate::gl!(sprite.data[5] = Sin(index, 32) + 256);
            sinY = Sin(index, 32) as i8;
        } else {
            crate::gl!(sprite.data[4] = Sin(index, 8) + 256);
            crate::gl!(sprite.data[5] = Sin(index, 8) + 256);
            sinY = Sin(index, 8) as i8;
        }
        let y: u16 = (sinY / 8) as u16;
        crate::gl!(sprite.y2 = y as i16);
        HandleSetAffineData(
            sprite,
            crate::gl!(sprite.data[4]),
            crate::gl!(sprite.data[5]),
            0,
        );
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShrinkGrowVibrate_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.y2 += 2);
        crate::gl!(sprite.data[6] = 40);
        crate::gl!(sprite.data[7] = 80);
    }
    ShrinkGrowVibrate(sprite);
}
pub(crate) fn Anim_ShrinkGrowVibrate(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.y2 += 2);
        crate::gl!(sprite.data[6] = 40);
        crate::gl!(sprite.data[7] = 40);
    }
    ShrinkGrowVibrate(sprite);
}
pub(crate) fn Anim_ShrinkGrowVibrate_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        HandleStartAffineAnim(sprite);
        crate::gl!(sprite.y2 += 2);
        crate::gl!(sprite.data[6] = 80);
        crate::gl!(sprite.data[7] = 80);
    }
    ShrinkGrowVibrate(sprite);
}
pub(crate) fn JoltRight(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 -= crate::gl!(sprite.data[2]));
    if crate::gl!(sprite.x2) as i32 <= -(crate::gl!(sprite.data[6]) as i32) {
        crate::gl!(sprite.x2 = -crate::gl!(sprite.data[6]));
        crate::gl!(sprite.data[7] = 2);
        crate::gl!(sprite.callback = Some(JoltRight_0));
    }
    TryFlipX(sprite);
}
pub(crate) fn JoltRight_0(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 += crate::gl!(sprite.data[7]));
    crate::gl!(sprite.data[7] += 1);
    if crate::gl!(sprite.x2) >= 0 {
        crate::gl!(sprite.callback = Some(JoltRight_1));
    }
    TryFlipX(sprite);
}
pub(crate) fn JoltRight_1(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 += crate::gl!(sprite.data[7]));
    crate::gl!(sprite.data[7] += 1);
    if crate::gl!(sprite.x2) > crate::gl!(sprite.data[6]) {
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[6]));
        crate::gl!(sprite.callback = Some(JoltRight_2));
    }
    TryFlipX(sprite);
}
pub(crate) fn JoltRight_2(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    if crate::gl!(sprite.data[3]) >= crate::gl!(sprite.data[5]) {
        crate::gl!(sprite.callback = Some(JoltRight_3));
    } else {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[4]));
        crate::gl!(sprite.data[4] *= -1);
        crate::gl!(sprite.data[3] += 1);
    }
    TryFlipX(sprite);
}
pub(crate) fn JoltRight_3(sprite: &crate::global::Global<Sprite>) {
    TryFlipX(sprite);
    crate::gl!(sprite.x2 -= 2);
    if crate::gl!(sprite.x2) <= 0 {
        crate::gl!(sprite.x2 = 0);
        ResetSpriteAfterAnim(sprite);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    }
    TryFlipX(sprite);
}
pub(crate) fn Anim_JoltRight_Fast(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[7] = 4);
    crate::gl!(sprite.data[6] = 12);
    crate::gl!(sprite.data[5] = 16);
    crate::gl!(sprite.data[4] = 4);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[2] = 2);
    crate::gl!(sprite.callback = Some(JoltRight));
}
pub(crate) fn Anim_JoltRight(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[7] = 2);
    crate::gl!(sprite.data[6] = 8);
    crate::gl!(sprite.data[5] = 12);
    crate::gl!(sprite.data[4] = 2);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[2] = 1);
    crate::gl!(sprite.callback = Some(JoltRight));
}
pub(crate) fn Anim_JoltRight_Slow(sprite: &crate::global::Global<Sprite>) {
    HandleStartAffineAnim(sprite);
    crate::gl!(sprite.data[7] = 0);
    crate::gl!(sprite.data[6] = 6);
    crate::gl!(sprite.data[5] = 6);
    crate::gl!(sprite.data[4] = 2);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[2] = 1);
    crate::gl!(sprite.callback = Some(JoltRight));
}
fn SetShakeFlashYellowPos(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[1]));
    if crate::gl!(sprite.data[0]) > 1 {
        crate::gl!(sprite.data[1] *= -1);
        crate::gl!(sprite.data[0] = 0);
    } else {
        crate::gl!(sprite.data[0] += 1);
    }
}
fn ShakeFlashYellow(sprite: &crate::global::Global<Sprite>) {
    let array: crate::global::Loan<'_, YellowFlashData> =
        sShakeYellowFlashData[crate::gl!(sprite.data[3])];
    SetShakeFlashYellowPos(sprite);
    if (*array.at(crate::gl!(sprite.data[6]))).time == 255 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        if crate::gl!(sprite.data[4]) == 1 {
            if (*array.at(crate::gl!(sprite.data[6]))).isYellow != 0 {
                BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 16, 1023);
            } else {
                BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 1023);
            }
            crate::gl!(sprite.data[4] = 0);
        }
        if (*array.at(crate::gl!(sprite.data[6]))).time as i16 == crate::gl!(sprite.data[5]) {
            crate::gl!(sprite.data[4] = 1);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[6] += 1);
        } else {
            crate::gl!(sprite.data[5] += 1);
        }
    }
}
pub(crate) fn Anim_ShakeFlashYellow_Fast(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[2])
    }) == 1
    {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.data[3] = 0);
    }
    ShakeFlashYellow(sprite);
}
pub(crate) fn Anim_ShakeFlashYellow(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[2])
    }) == 1
    {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.data[3] = 1);
    }
    ShakeFlashYellow(sprite);
}
pub(crate) fn Anim_ShakeFlashYellow_Slow(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[2])
    }) == 1
    {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.data[3] = 2);
    }
    ShakeFlashYellow(sprite);
}
fn ShakeGlow_Blend(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) > 127 {
        BlendPalette(crate::gl!(sprite.data[7]) as u16, 16, 0, 31);
        crate::gl!(sprite.callback = Some(WaitAnimEnd));
    } else {
        crate::gl!(sprite.data[6] = Sin(crate::gl!(sprite.data[2]), 12));
        BlendPalette(
            crate::gl!(sprite.data[7]) as u16,
            16,
            crate::gl!(sprite.data[6]) as u8,
            sColors_0[crate::gl!(sprite.data[1])],
        );
    }
}
fn ShakeGlow_Move(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[3]) < crate::gl!(sprite.data[4]) {
        TryFlipX(sprite);
        if crate::gl!(sprite.data[5]) > crate::gl!(sprite.data[0]) {
            if ({
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[3])
            }) < crate::gl!(sprite.data[4])
            {
                crate::gl!(sprite.data[5] = 0);
            }
            crate::gl!(sprite.x2 = 0);
        } else {
            let sign: i8 = 1 - (crate::gl!(sprite.data[3]) % 2) as i8 * 2;
            crate::gl!(
                sprite.x2 = sign as i16
                    * Sin(
                        (div_i32(
                            crate::gl!(sprite.data[5]) as i32 * 384,
                            crate::gl!(sprite.data[0]) as i32
                        ) % 256) as i16,
                        6,
                    )
            );
            crate::gl!(sprite.data[5] += 1);
        }
        TryFlipX(sprite);
    }
}
pub(crate) fn Anim_ShakeGlowRed_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 10);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 2);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_RED);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShakeGlowRed(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 20);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_RED);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShakeGlowRed_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 80);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_RED);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShakeGlowGreen_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 10);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 2);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_GREEN);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShakeGlowGreen(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 20);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_GREEN);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShakeGlowGreen_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 80);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_GREEN);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShakeGlowBlue_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 10);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 2);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_BLUE);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShakeGlowBlue(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 20);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_BLUE);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn Anim_ShakeGlowBlue_Slow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[7] = 0x100 + crate::gl!(sprite.oam.paletteNum()) as i16 * 16);
        crate::gl!(sprite.data[0] = 80);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[1] = SHAKEGLOW_BLUE);
    }
    if crate::gl!(sprite.data[2]) % 2 == 0 {
        ShakeGlow_Blend(sprite);
    }
    if crate::gl!(sprite.data[2]) as i32
        >= (128 - crate::gl!(sprite.data[0]) as i32 * crate::gl!(sprite.data[4]) as i32) / 2
    {
        ShakeGlow_Move(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn WaitAnimEnd(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
