//! Translated from `src/battle_anim_mons.c` by tools/rustport/c2rs.py.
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
    clippy::too_many_arguments,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::battle_anim::{
    DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible, IsContest,
    RelocateBattleBgPal, gAnimFriendship, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim::{gAnimBattlerSpecies, gBattleAnimArgs};
use crate::battle_anim_utility_funcs::{GetAnimBgAttribute, SetAnimBgAttribute};
use crate::battle_main::{
    AnimSetCenterToCornerVecX, gBattleAnimBgTileBuffer, gBattleAnimBgTilemapBuffer,
    gBattleSpritesDataPtr, gBattleTypeFlags, gBattlersCount, gMonSpritesGfxPtr,
    gTransformedPersonalities,
};
use crate::battle_main::{
    gBattleMonForms, gBattlerPartyIndexes, gBattlerPositions, gBattlerSpriteIds,
};
use crate::bg::{CopyBgTilemapBufferToVram, FillBgTilemapBufferRect};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::gContestResources;
use crate::gpu_regs::SetGpuReg;
use crate::palette::{LoadCompressedPalette, PaletteStruct_ResetById};
use crate::pokemon::{
    GetMonData2, GetMonSpritePalFromSpeciesAndPersonality, ShouldIgnoreDeoxysForm, gEnemyParty,
    gPlayerParty,
};
use crate::pokemon_icon::UpdateMonIconFrame;
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{AllocSpritePalette, FreeSpritePaletteByTag, IndexOfSpritePaletteTag};
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
    }
}
/// `CreateInvisibleSpriteWithCallback` with this module's view of its types.
#[inline]
fn CreateInvisibleSpriteWithCallback(a0: Option<fn(crate::global::Ref<Sprite>)>) -> u8 {
    crate::util::CreateInvisibleSpriteWithCallback(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
/// `LoadBgTiles` with this module's view of its types.
#[inline]
fn LoadBgTiles(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTiles(a0, a1.rom().cast(), a2, a3)
}
/// `LoadSpecialPokePic_2` with this module's view of its types.
#[inline]
fn LoadSpecialPokePic_2(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
    a4: u8,
) {
    crate::decompress::LoadSpecialPokePic_2(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
        a4,
    );
}
/// `LoadSpecialPokePic_DontHandleDeoxys` with this module's view of its types.
#[inline]
fn LoadSpecialPokePic_DontHandleDeoxys(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
    a4: u8,
) {
    crate::decompress::LoadSpecialPokePic_DontHandleDeoxys(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
        a4,
    );
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `RequestDma3Copy` with this module's view of its types.
#[inline]
fn RequestDma3Copy(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
    a2: u16,
    a3: u8,
) -> i16 {
    crate::dma3_manager::RequestDma3Copy(a0.rom(), a1, a2, a3)
}
// The C's names for task and sprite data slots.
const sActiveTime: usize = 0;
const sCirclePos: usize = 0;
const sMoveSteps: usize = 0;
const tBattlerSpriteId: usize = 0;
const sAmplitude: usize = 1;
const sSpeedX: usize = 1;
const sStartX: usize = 1;
const sTaskId: usize = 1;
const tMoveSpeed: usize = 1;
const sCircleSpeed: usize = 2;
const sSpeedY: usize = 2;
const sSpriteId: usize = 2;
const sTargetX: usize = 2;
const tState: usize = 2;
const sDuration: usize = 3;
const sStartY: usize = 3;
const tCounter: usize = 3;
const sAmplitudeSpeed: usize = 4;
const sAmplitudeY: usize = 4;
const sCirclePosY: usize = 4;
const sTargetY: usize = 4;
const tPaletteNum: usize = 4;
const sAmplitudeChange: usize = 5;
const sCircleSpeedY: usize = 5;
const tNumTracesActive: usize = 5;
const tPriority: usize = 6;
// Data tables (translate with cdata.py): sBattlerCoords gCastformFrontSpriteCoords sCastformElevations sCastformBackSpriteYCoords sSpriteTemplates_MoveEffectMons sSpriteSheets_MoveEffectMons

const BG_ANIM_PAL_1: u8 = 8;
const BG_ANIM_PAL_2: u8 = 9;
const BG_ANIM_PAL_CONTEST: u8 = 14;

static gCastformFrontSpriteCoords: Table<CArray<MonCoords, 4>> =
    Table((&raw const crate::data::battle_anim_mons::gCastformFrontSpriteCoords).cast());
static sBattlerCoords: Table<CArray<CArray<UCoords8, 4>, 2>> =
    Table((&raw const crate::data::battle_anim_mons::sBattlerCoords).cast());
static sCastformBackSpriteYCoords: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_anim_mons::sCastformBackSpriteYCoords).cast());
static sCastformElevations: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_anim_mons::sCastformElevations).cast());
static sSpriteSheets_MoveEffectMons: Table<CArray<SpriteSheet, 2>> =
    Table((&raw const crate::data::battle_anim_mons::sSpriteSheets_MoveEffectMons).cast());
static sSpriteTemplates_MoveEffectMons: Table<CArray<SpriteTemplate, 2>> =
    Table((&raw const crate::data::battle_anim_mons::sSpriteTemplates_MoveEffectMons).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAnimTaskAffineAnim: crate::global::Slot<AffineAnimCmd> =
    crate::global::Slot::new();

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `ArcTan2` with this module's view of its types.
#[inline]
fn ArcTan2(a0: i16, a1: i16) -> u16 {
    unsafe { crate::syscall::ArcTan2(a0, a1) }
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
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

#[unsafe(no_mangle)]
pub fn GetBattlerSpriteCoord(battler: u8, mut coordType: u8) -> u8 {
    let mut retVal: u8 = 0;
    let mut species: u16 = 0;
    let mut spriteInfo: crate::global::Loan<'_, BattleSpriteInfo> = crate::global::Link::NULL;
    if IsContest() != 0 && coordType == BATTLER_COORD_Y_PIC_OFFSET && battler == 3 {
        coordType = BATTLER_COORD_Y;
    }
    match coordType {
        BATTLER_COORD_X | BATTLER_COORD_X_2 => {
            retVal = sBattlerCoords[gBattleTypeFlags.get() & 1][GetBattlerPosition(battler)].x;
        }
        BATTLER_COORD_Y => {
            retVal = sBattlerCoords[gBattleTypeFlags.get() & 1][GetBattlerPosition(battler)].y;
        }
        _ => {
            if IsContest() != 0 {
                if crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).hasTargetAnim())
                    != 0
                {
                    species = crate::gl!(
                        (crate::gl!((gContestResources.r()).moveAnim).r()).targetSpecies
                    );
                } else {
                    species =
                        crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).species);
                }
            } else {
                if GetBattlerSide(battler) != B_SIDE_PLAYER {
                    spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
                    if (*spriteInfo.at(battler)).transformSpecies == 0 {
                        species = GetMonData2(
                            crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                            MON_DATA_SPECIES,
                        ) as u16;
                    } else {
                        species = (*spriteInfo.at(battler)).transformSpecies;
                    }
                } else {
                    spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
                    if (*spriteInfo.at(battler)).transformSpecies == 0 {
                        species = GetMonData2(
                            crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                            MON_DATA_SPECIES,
                        ) as u16;
                    } else {
                        species = (*spriteInfo.at(battler)).transformSpecies;
                    }
                }
            }
            if coordType == BATTLER_COORD_Y_PIC_OFFSET {
                retVal = GetBattlerSpriteFinal_Y(battler, species, TRUE);
            } else {
                retVal = GetBattlerSpriteFinal_Y(battler, species, FALSE);
            }
        }
    }
    retVal
}
pub fn GetBattlerYDelta(battler: u8, species: u16) -> u8 {
    let mut letter: u16 = 0;
    let mut personality: u32 = 0;
    let mut spriteInfo: crate::global::Loan<'_, BattleSpriteInfo> = crate::global::Link::NULL;
    let mut ret: u8 = 0;
    let mut coordSpecies: u16 = 0;
    if GetBattlerSide(battler) == B_SIDE_PLAYER || IsContest() != 0 {
        if species == SPECIES_UNOWN {
            if IsContest() != 0 {
                if crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).hasTargetAnim())
                    != 0
                {
                    personality = crate::gl!(
                        (crate::gl!((gContestResources.r()).moveAnim).r()).targetPersonality
                    );
                } else {
                    personality =
                        crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).personality);
                }
            } else {
                spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
                if (*spriteInfo.at(battler)).transformSpecies == 0 {
                    personality = GetMonData2(
                        crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                        MON_DATA_PERSONALITY,
                    );
                } else {
                    personality = crate::gl!(gTransformedPersonalities[battler]);
                }
            }
            letter = (((personality & 0x03000000) >> 18
                | (personality & 0x00030000) >> 12
                | (personality & 0x00000300) >> 6
                | (personality & 0x00000003))
                % 28) as u16;
            if letter == 0 {
                coordSpecies = species;
            } else {
                coordSpecies = letter + SPECIES_UNOWN_B - 1;
            }
            ret = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gMonBackPicCoords,
            ))[coordSpecies]
                .y_offset;
        } else if species == SPECIES_CASTFORM {
            ret = sCastformBackSpriteYCoords[crate::gl!(gBattleMonForms[battler])];
        } else if species > NUM_SPECIES {
            ret = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gMonBackPicCoords,
            ))[0]
                .y_offset;
        } else {
            ret = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gMonBackPicCoords,
            ))[species]
                .y_offset;
        }
    } else {
        if species == SPECIES_UNOWN {
            spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
            if (*spriteInfo.at(battler)).transformSpecies == 0 {
                personality = GetMonData2(
                    crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    MON_DATA_PERSONALITY,
                );
            } else {
                personality = crate::gl!(gTransformedPersonalities[battler]);
            }
            letter = (((personality & 0x03000000) >> 18
                | (personality & 0x00030000) >> 12
                | (personality & 0x00000300) >> 6
                | (personality & 0x00000003))
                % 28) as u16;
            if letter == 0 {
                coordSpecies = species;
            } else {
                coordSpecies = letter + SPECIES_UNOWN_B - 1;
            }
            ret = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gMonFrontPicCoords,
            ))[coordSpecies]
                .y_offset;
        } else if species == SPECIES_CASTFORM {
            ret = gCastformFrontSpriteCoords[crate::gl!(gBattleMonForms[battler])].y_offset;
        } else if species > NUM_SPECIES {
            ret = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gMonFrontPicCoords,
            ))[0]
                .y_offset;
        } else {
            ret = (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gMonFrontPicCoords,
            ))[species]
                .y_offset;
        }
    }
    ret
}
pub fn GetBattlerElevation(battler: u8, species: u16) -> u8 {
    let mut ret: u8 = 0;
    if GetBattlerSide(battler) == B_SIDE_OPPONENT && IsContest() == 0 {
        if species == SPECIES_CASTFORM {
            ret = sCastformElevations[crate::gl!(gBattleMonForms[battler])];
        } else if species > NUM_SPECIES {
            ret = (*crate::c::view::<CArray<u8, 412>, _>(
                &crate::data::data_tables::gEnemyMonElevation,
            ))[0];
        } else {
            ret = (*crate::c::view::<CArray<u8, 412>, _>(
                &crate::data::data_tables::gEnemyMonElevation,
            ))[species];
        }
    }
    ret
}
pub fn GetBattlerSpriteFinal_Y(battler: u8, species: u16, a3: u8) -> u8 {
    let mut offset: u16 = 0;
    let mut y: u8 = 0;
    if GetBattlerSide(battler) == B_SIDE_PLAYER || IsContest() != 0 {
        offset = GetBattlerYDelta(battler, species) as u16;
    } else {
        offset = GetBattlerYDelta(battler, species) as u16;
        offset -= GetBattlerElevation(battler, species) as u16;
    }
    y = offset as u8 + sBattlerCoords[gBattleTypeFlags.get() & 1][GetBattlerPosition(battler)].y;
    if a3 != 0 {
        if GetBattlerSide(battler) == B_SIDE_PLAYER {
            y += 8;
        }
        if y > 104 {
            y = 104;
        }
    }
    y
}
pub fn GetBattlerSpriteCoord2(battler: u8, coordType: u8) -> u8 {
    let mut species: u16 = 0;
    let mut spriteInfo: crate::global::Loan<'_, BattleSpriteInfo> = crate::global::Link::NULL;
    if coordType == BATTLER_COORD_Y_PIC_OFFSET || coordType == BATTLER_COORD_Y_PIC_OFFSET_DEFAULT {
        if IsContest() != 0 {
            if crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).hasTargetAnim()) != 0 {
                species =
                    crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).targetSpecies);
            } else {
                species = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).species);
            }
        } else {
            spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
            if (*spriteInfo.at(battler)).transformSpecies == 0 {
                species = crate::gl!(gAnimBattlerSpecies[battler]);
            } else {
                species = (*spriteInfo.at(battler)).transformSpecies;
            }
        }
        if coordType == BATTLER_COORD_Y_PIC_OFFSET {
            return GetBattlerSpriteFinal_Y(battler, species, TRUE);
        } else {
            return GetBattlerSpriteFinal_Y(battler, species, FALSE);
        }
    } else {
        return GetBattlerSpriteCoord(battler, coordType);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn GetBattlerSpriteDefault_Y(battler: u8) -> u8 {
    GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET_DEFAULT)
}
#[unsafe(no_mangle)]
pub fn GetSubstituteSpriteDefault_Y(battler: u8) -> u8 {
    let mut y: u16 = 0;
    if GetBattlerSide(battler) != B_SIDE_PLAYER {
        y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as u16 + 16;
    } else {
        y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as u16 + 17;
    }
    y as u8
}
pub fn GetBattlerYCoordWithElevation(battler: u8) -> u8 {
    let mut species: u16 = 0;
    let mut spriteInfo: crate::global::Loan<'_, BattleSpriteInfo> = crate::global::Link::NULL;
    let mut y: u8 = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y);
    if IsContest() == 0 {
        if GetBattlerSide(battler) != B_SIDE_PLAYER {
            spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
            if (*spriteInfo.at(battler)).transformSpecies == 0 {
                species = GetMonData2(
                    crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    MON_DATA_SPECIES,
                ) as u16;
            } else {
                species = (*spriteInfo.at(battler)).transformSpecies;
            }
        } else {
            spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
            if (*spriteInfo.at(battler)).transformSpecies == 0 {
                species = GetMonData2(
                    crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    MON_DATA_SPECIES,
                ) as u16;
            } else {
                species = (*spriteInfo.at(battler)).transformSpecies;
            }
        }
        if GetBattlerSide(battler) != B_SIDE_PLAYER {
            y -= GetBattlerElevation(battler, species);
        }
    }
    y
}
pub fn GetAnimBattlerSpriteId(animBattler: u8) -> u8 {
    if animBattler == ANIM_ATTACKER {
        if IsBattlerSpritePresent(gBattleAnimAttacker.get()) != 0 {
            let battler = gBattleAnimAttacker.get();
            return crate::gl!(gBattlerSpriteIds[battler]);
        } else {
            return SPRITE_NONE;
        }
    } else if animBattler == ANIM_TARGET {
        if IsBattlerSpritePresent(gBattleAnimTarget.get()) != 0 {
            let battler = gBattleAnimTarget.get();
            return crate::gl!(gBattlerSpriteIds[battler]);
        } else {
            return SPRITE_NONE;
        }
    } else if animBattler == ANIM_ATK_PARTNER {
        if IsBattlerSpriteVisible(gBattleAnimAttacker.get() ^ 2) == 0 {
            return SPRITE_NONE;
        } else {
            return {
                let gl_i0 = gBattleAnimAttacker.get() as i32 ^ 2;
                crate::gl!(gBattlerSpriteIds[gl_i0])
            };
        }
    } else {
        if IsBattlerSpriteVisible(gBattleAnimTarget.get() ^ 2) != 0 {
            return {
                let gl_i1 = gBattleAnimTarget.get() as i32 ^ 2;
                crate::gl!(gBattlerSpriteIds[gl_i1])
            };
        } else {
            return SPRITE_NONE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn StoreSpriteCallbackInData6(
    sprite: &crate::global::Global<Sprite>,
    callback: Option<fn(crate::global::Ref<Sprite>)>,
) {
    crate::gl!(
        sprite.data[6] = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, usize>(callback)
        } as u32 as i16
    );
    crate::gl!(
        sprite.data[7] = (unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, usize>(callback)
        } as u32
            >> 16) as i16
    );
}
pub fn SetCallbackToStoredInData6(sprite: &crate::global::Global<Sprite>) {
    let callback: u32 =
        crate::gl!(sprite.data[6]) as u16 as u32 | (crate::gl!(sprite.data[7]) as u32) << 16;
    crate::gl!(
        sprite.callback = unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<usize, Option<fn(crate::global::Ref<Sprite>)>>(callback as usize)
        }
    );
}
pub fn TranslateSpriteInCircle(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sDuration]) != 0 {
        crate::gl!(
            sprite.x2 = Sin(
                crate::gl!(sprite.data[sCirclePos]),
                crate::gl!(sprite.data[sAmplitude])
            )
        );
        crate::gl!(
            sprite.y2 = Cos(
                crate::gl!(sprite.data[sCirclePos]),
                crate::gl!(sprite.data[sAmplitude])
            )
        );
        crate::gl!(sprite.data[sCirclePos] += crate::gl!(sprite.data[sCircleSpeed]));
        if crate::gl!(sprite.data[sCirclePos]) >= 0x100 {
            crate::gl!(sprite.data[sCirclePos] -= 0x100);
        } else if crate::gl!(sprite.data[sCirclePos]) < 0 {
            crate::gl!(sprite.data[sCirclePos] += 0x100);
        }
        crate::gl!(sprite.data[sDuration] -= 1);
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn TranslateSpriteInGrowingCircle(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sDuration]) != 0 {
        crate::gl!(
            sprite.x2 = Sin(
                crate::gl!(sprite.data[sCirclePos]),
                (crate::gl!(sprite.data[sAmplitudeChange]) >> 8)
                    + crate::gl!(sprite.data[sAmplitude]),
            )
        );
        crate::gl!(
            sprite.y2 = Cos(
                crate::gl!(sprite.data[sCirclePos]),
                (crate::gl!(sprite.data[sAmplitudeChange]) >> 8)
                    + crate::gl!(sprite.data[sAmplitude]),
            )
        );
        crate::gl!(sprite.data[sCirclePos] += crate::gl!(sprite.data[sCircleSpeed]));
        crate::gl!(sprite.data[sAmplitudeChange] += crate::gl!(sprite.data[sAmplitudeSpeed]));
        if crate::gl!(sprite.data[sCirclePos]) >= 0x100 {
            crate::gl!(sprite.data[sCirclePos] -= 0x100);
        } else if crate::gl!(sprite.data[sCirclePos]) < 0 {
            crate::gl!(sprite.data[sCirclePos] += 0x100);
        }
        crate::gl!(sprite.data[sDuration] -= 1);
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
fn TranslateSpriteInLissajousCurve(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sDuration]) != 0 {
        crate::gl!(
            sprite.x2 = Sin(
                crate::gl!(sprite.data[0]),
                crate::gl!(sprite.data[sAmplitude])
            )
        );
        crate::gl!(
            sprite.y2 = Cos(
                crate::gl!(sprite.data[sCirclePosY]),
                crate::gl!(sprite.data[sAmplitude])
            )
        );
        crate::gl!(sprite.data[0] += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.data[sCirclePosY] += crate::gl!(sprite.data[sCircleSpeedY]));
        if crate::gl!(sprite.data[0]) >= 0x100 {
            crate::gl!(sprite.data[0] -= 0x100);
        } else if crate::gl!(sprite.data[0]) < 0 {
            crate::gl!(sprite.data[0] += 0x100);
        }
        if crate::gl!(sprite.data[sCirclePosY]) >= 0x100 {
            crate::gl!(sprite.data[sCirclePosY] -= 0x100);
        } else if crate::gl!(sprite.data[sCirclePosY]) < 0 {
            crate::gl!(sprite.data[sCirclePosY] += 0x100);
        }
        crate::gl!(sprite.data[sDuration] -= 1);
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn TranslateSpriteInEllipse(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sDuration]) != 0 {
        crate::gl!(
            sprite.x2 = Sin(
                crate::gl!(sprite.data[sCirclePos]),
                crate::gl!(sprite.data[1])
            )
        );
        crate::gl!(
            sprite.y2 = Cos(
                crate::gl!(sprite.data[sCirclePos]),
                crate::gl!(sprite.data[sAmplitudeY])
            )
        );
        crate::gl!(sprite.data[sCirclePos] += crate::gl!(sprite.data[sCircleSpeed]));
        if crate::gl!(sprite.data[sCirclePos]) >= 0x100 {
            crate::gl!(sprite.data[sCirclePos] -= 0x100);
        } else if crate::gl!(sprite.data[sCirclePos]) < 0 {
            crate::gl!(sprite.data[sCirclePos] += 0x100);
        }
        crate::gl!(sprite.data[sDuration] -= 1);
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn WaitAnimForDuration(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub(crate) fn AnimPosToTranslateLinear(sprite: crate::global::Ref<Sprite>) {
    ConvertPosDataToTranslateLinearData(sprite);
    crate::gl!(sprite.callback = Some(TranslateSpriteLinear));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub fn ConvertPosDataToTranslateLinearData(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) > crate::gl!(sprite.data[2]) {
        crate::gl!(sprite.data[0] = -crate::gl!(sprite.data[0]));
    }
    let xDiff: i32 = crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32;
    let old: i16 = crate::gl!(sprite.data[0]);
    crate::gl!(
        sprite.data[0] = (if div_i32(xDiff, crate::gl!(sprite.data[0]) as i32) < 0 {
            -div_i32(xDiff, crate::gl!(sprite.data[0]) as i32)
        } else {
            div_i32(xDiff, crate::gl!(sprite.data[0]) as i32)
        }) as i16
    );
    crate::gl!(
        sprite.data[2] = div_i32(
            crate::gl!(sprite.data[sTargetY]) as i32 - crate::gl!(sprite.data[sStartY]) as i32,
            crate::gl!(sprite.data[0]) as i32,
        ) as i16
    );
    crate::gl!(sprite.data[1] = old);
}
pub fn TranslateSpriteLinear(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sMoveSteps]) > 0 {
        crate::gl!(sprite.data[sMoveSteps] -= 1);
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[sSpeedX]));
        crate::gl!(sprite.y2 += crate::gl!(sprite.data[sSpeedY]));
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn TranslateSpriteLinearFixedPoint(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[3]) >> 8);
        crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) >> 8);
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub(crate) fn TranslateSpriteLinearFixedPointIconFrame(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[3]) >> 8);
        crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) >> 8);
    } else {
        SetCallbackToStoredInData6(sprite);
    }
    UpdateMonIconFrame(sprite);
}
fn TranslateSpriteToBattleTargetPos(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sStartX] = crate::gl!(sprite.x) + crate::gl!(sprite.x2));
    crate::gl!(sprite.data[sStartY] = crate::gl!(sprite.y) + crate::gl!(sprite.y2));
    crate::gl!(
        sprite.data[sTargetX] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[sTargetY] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.callback = Some(AnimPosToTranslateLinear));
}
pub fn TranslateSpriteLinearById(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
        {
            let gl_i2 = crate::gl!(sprite.data[3]);
            crate::gl!(gSprites[gl_i2].x2 += crate::gl!(sprite.data[1]))
        };
        {
            let gl_i3 = crate::gl!(sprite.data[3]);
            crate::gl!(gSprites[gl_i3].y2 += crate::gl!(sprite.data[2]))
        };
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn TranslateSpriteLinearByIdFixedPoint(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
        {
            let gl_i4 = crate::gl!(sprite.data[5]);
            crate::gl!(gSprites[gl_i4].x2 = crate::gl!(sprite.data[3]) >> 8)
        };
        {
            let gl_i5 = crate::gl!(sprite.data[5]);
            crate::gl!(gSprites[gl_i5].y2 = crate::gl!(sprite.data[4]) >> 8)
        };
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn TranslateSpriteLinearAndFlicker(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) >> 8);
        crate::gl!(sprite.data[2] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) >> 8);
        crate::gl!(sprite.data[4] += crate::gl!(sprite.data[3]));
        if rem_i32(
            crate::gl!(sprite.data[0]) as i32,
            crate::gl!(sprite.data[5]) as i32,
        ) == 0
            && crate::gl!(sprite.data[5]) != 0
        {
            crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        }
    } else {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn DestroySpriteAndMatrix(sprite: &crate::global::Global<Sprite>) {
    FreeSpriteOamMatrix(sprite);
    DestroyAnimSprite(sprite);
}
fn TranslateSpriteToBattleAttackerPos(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sStartX] = crate::gl!(sprite.x) + crate::gl!(sprite.x2));
    crate::gl!(sprite.data[sStartY] = crate::gl!(sprite.y) + crate::gl!(sprite.y2));
    crate::gl!(
        sprite.data[sTargetX] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[sTargetY] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.callback = Some(AnimPosToTranslateLinear));
}
fn EndUnkPaletteAnim(sprite: &crate::global::Global<Sprite>) {
    PaletteStruct_ResetById(crate::gl!(sprite.data[5]) as u16);
    DestroySpriteAndMatrix(sprite);
}
pub fn RunStoredCallbackWhenAffineAnimEnds(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn RunStoredCallbackWhenAnimEnds(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn DestroyAnimSpriteAndDisableBlend(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    DestroyAnimSprite(sprite);
}
pub fn DestroyAnimVisualTaskAndDisableBlend(taskId: u8) {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    DestroyAnimVisualTask(taskId);
}
pub fn SetSpriteCoordsToAnimAttackerCoords(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
}
pub fn SetAnimSpriteInitialXOffset(sprite: &crate::global::Global<Sprite>, xOffset: i16) {
    let attackerX: u16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as u16;
    let targetX: u16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as u16;
    if attackerX > targetX {
        crate::gl!(sprite.x -= xOffset);
    } else if attackerX < targetX {
        crate::gl!(sprite.x += xOffset);
    } else {
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            crate::gl!(sprite.x -= xOffset);
        } else {
            crate::gl!(sprite.x += xOffset);
        }
    }
}
pub fn InitAnimArcTranslation(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.data[6] = div_i32(0x8000, crate::gl!(sprite.data[0]) as i32) as i16);
    crate::gl!(sprite.data[7] = 0);
}
pub fn TranslateAnimHorizontalArc(sprite: &crate::global::Global<Sprite>) -> u8 {
    if AnimTranslateLinear(sprite) != 0 {
        return TRUE;
    }
    crate::gl!(sprite.data[7] += crate::gl!(sprite.data[6]));
    crate::gl!(
        sprite.y2 += Sin(
            (crate::gl!(sprite.data[7]) >> 8) as u8 as i16,
            crate::gl!(sprite.data[5])
        )
    );
    FALSE
}
pub fn TranslateAnimVerticalArc(sprite: &crate::global::Global<Sprite>) -> u8 {
    if AnimTranslateLinear(sprite) != 0 {
        return TRUE;
    }
    crate::gl!(sprite.data[7] += crate::gl!(sprite.data[6]));
    crate::gl!(
        sprite.x2 += Sin(
            (crate::gl!(sprite.data[7]) >> 8) as u8 as i16,
            crate::gl!(sprite.data[5])
        )
    );
    FALSE
}
pub fn SetSpritePrimaryCoordsFromSecondaryCoords(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(sprite.x2));
    crate::gl!(sprite.y += crate::gl!(sprite.y2));
    crate::gl!(sprite.x2 = 0);
    crate::gl!(sprite.y2 = 0);
}
pub fn InitSpritePosToAnimTarget(sprite: &crate::global::Global<Sprite>, respectMonPicOffsets: u8) {
    if respectMonPicOffsets == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord2(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord2(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
        );
    }
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
}
pub fn InitSpritePosToAnimAttacker(
    sprite: &crate::global::Global<Sprite>,
    respectMonPicOffsets: u8,
) {
    if respectMonPicOffsets == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord2(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord2(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord2(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord2(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                as i16
        );
    }
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
}
#[unsafe(no_mangle)]
pub fn GetBattlerSide(battler: u8) -> u8 {
    crate::gl!(gBattlerPositions[battler]) & 1
}
#[unsafe(no_mangle)]
pub fn GetBattlerPosition(battler: u8) -> u8 {
    crate::gl!(gBattlerPositions[battler])
}
#[unsafe(no_mangle)]
pub fn GetBattlerAtPosition(position: u8) -> u8 {
    let mut i: u8 = 0;
    while i < gBattlersCount.get() {
        if crate::gl!(gBattlerPositions[i]) == position {
            break;
        }
        i += 1;
    }
    i
}
pub fn IsBattlerSpritePresent(battler: u8) -> u8 {
    if IsContest() != 0 {
        if gBattleAnimAttacker.get() == battler {
            return TRUE;
        } else if gBattleAnimTarget.get() == battler {
            return TRUE;
        } else {
            return FALSE;
        }
    } else {
        if crate::gl!(gBattlerPositions[battler]) == 0xff {
            return FALSE;
        } else if GetBattlerSide(battler) != B_SIDE_PLAYER {
            if GetMonData2(
                crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                MON_DATA_HP,
            ) != 0
            {
                return TRUE;
            }
        } else {
            if GetMonData2(
                crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                MON_DATA_HP,
            ) != 0
            {
                return TRUE;
            }
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn IsDoubleBattle() -> u8 {
    gBattleTypeFlags.get() as u8 & 1
}
pub fn GetBattleAnimBg1Data(out: &crate::global::Global<BattleAnimBgData>) {
    if IsContest() != 0 {
        crate::gl!(out.bgTiles = crate::gl!(gBattleAnimBgTileBuffer));
        crate::gl!(
            out.bgTilemap = {
                // SAFETY: a global.
                crate::gl!(gBattleAnimBgTilemapBuffer).cast()
            }
        );
        crate::gl!(out.paletteId = BG_ANIM_PAL_CONTEST);
        crate::gl!(out.bgId = 1);
        crate::gl!(out.tilesOffset = 0);
        crate::gl!(out.unused = 0);
    } else {
        crate::gl!(out.bgTiles = crate::gl!(gBattleAnimBgTileBuffer));
        crate::gl!(
            out.bgTilemap = {
                // SAFETY: a global.
                crate::gl!(gBattleAnimBgTilemapBuffer).cast()
            }
        );
        crate::gl!(out.paletteId = BG_ANIM_PAL_1);
        crate::gl!(out.bgId = 1);
        crate::gl!(out.tilesOffset = 0x200);
        crate::gl!(out.unused = 0);
    }
}
pub fn GetBattleAnimBgData(out: &crate::global::Global<BattleAnimBgData>, bgId: u32) {
    if IsContest() != 0 {
        crate::gl!(out.bgTiles = crate::gl!(gBattleAnimBgTileBuffer));
        crate::gl!(
            out.bgTilemap = {
                // SAFETY: a global.
                crate::gl!(gBattleAnimBgTilemapBuffer).cast()
            }
        );
        crate::gl!(out.paletteId = BG_ANIM_PAL_CONTEST);
        crate::gl!(out.bgId = 1);
        crate::gl!(out.tilesOffset = 0);
        crate::gl!(out.unused = 0);
    } else if bgId == 1 {
        GetBattleAnimBg1Data(out);
    } else {
        crate::gl!(out.bgTiles = crate::gl!(gBattleAnimBgTileBuffer));
        crate::gl!(
            out.bgTilemap = {
                // SAFETY: a global.
                crate::gl!(gBattleAnimBgTilemapBuffer).cast()
            }
        );
        crate::gl!(out.paletteId = BG_ANIM_PAL_2);
        crate::gl!(out.bgId = 2);
        crate::gl!(out.tilesOffset = 0x300);
        crate::gl!(out.unused = 0);
    }
}
pub fn GetBgDataForTransform(out: &crate::global::Global<BattleAnimBgData>, battler: u8) {
    crate::gl!(out.bgTiles = crate::gl!(gBattleAnimBgTileBuffer));
    crate::gl!(
        out.bgTilemap = {
            // SAFETY: a global.
            crate::gl!(gBattleAnimBgTilemapBuffer).cast()
        }
    );
    if IsContest() != 0 {
        crate::gl!(out.paletteId = BG_ANIM_PAL_CONTEST);
        crate::gl!(out.bgId = 1);
        crate::gl!(out.tilesOffset = 0);
        crate::gl!(out.unused = 0);
    } else if GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) == 1 {
        crate::gl!(out.paletteId = BG_ANIM_PAL_1);
        crate::gl!(out.bgId = 1);
        crate::gl!(out.tilesOffset = 0x200);
        crate::gl!(out.unused = 0);
    } else {
        crate::gl!(out.paletteId = BG_ANIM_PAL_2);
        crate::gl!(out.bgId = 2);
        crate::gl!(out.tilesOffset = 0x300);
        crate::gl!(out.unused = 0);
    }
}
pub fn ClearBattleAnimBg(bgId: u32) {
    let mut bgAnimData: BattleAnimBgData = zeroed();
    GetBattleAnimBgData(crate::global::lend(&mut bgAnimData), bgId);
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                bgAnimData.bgTiles.cast(),
                0x5000800,
            );
        }
    }
    LoadBgTiles(
        bgAnimData.bgId,
        bgAnimData.bgTiles.cast(),
        0x2000,
        bgAnimData.tilesOffset,
    );
    FillBgTilemapBufferRect(bgAnimData.bgId, 0, 0, 0, 32, 64, 17);
    CopyBgTilemapBufferToVram(bgAnimData.bgId);
}
pub fn AnimLoadCompressedBgGfx(bgId: u32, src: crate::global::Loan<'_, u32>, tilesOffset: u32) {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::gl!(gBattleAnimBgTileBuffer).cast(),
                0x5000800,
            );
        }
    }
    LZDecompressWram(src, crate::gl!(gBattleAnimBgTileBuffer).cast());
    LoadBgTiles(
        bgId as u8,
        crate::gl!(gBattleAnimBgTileBuffer).cast(),
        0x2000,
        tilesOffset as u16,
    );
}
fn InitAnimBgTilemapBuffer(bgId: u32, src: crate::global::Loan<'_, u8>) {
    FillBgTilemapBufferRect(bgId as u8, 0, 0, 0, 32, 64, 17);
    CopyToBgTilemapBuffer(bgId as u8, src.cast(), 0, 0);
}
pub fn AnimLoadCompressedBgTilemap(bgId: u32, src: crate::global::Loan<'_, u8>) {
    InitAnimBgTilemapBuffer(bgId, src);
    CopyBgTilemapBufferToVram(bgId as u8);
}
pub fn AnimLoadCompressedBgTilemapHandleContest(
    data: &crate::global::Global<BattleAnimBgData>,
    src: crate::global::Loan<'_, u8>,
    largeScreen: u32,
) {
    InitAnimBgTilemapBuffer(crate::gl!(data.bgId) as u32, src);
    if IsContest() == TRUE {
        RelocateBattleBgPal(
            crate::gl!(data.paletteId) as u16,
            crate::gl!(data.bgTilemap),
            0,
            largeScreen as u8,
        );
    }
    CopyBgTilemapBufferToVram(crate::gl!(data.bgId));
}
pub fn GetBattleBgPaletteNum() -> u8 {
    if IsContest() != 0 {
        return 1;
    } else {
        return 2;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn UpdateAnimBg3ScreenSize(largeScreenSize: u8) {
    if largeScreenSize == 0 || IsContest() != 0 {
        SetAnimBgAttribute(3, BG_ANIM_SCREEN_SIZE, 0);
        SetAnimBgAttribute(3, BG_ANIM_AREA_OVERFLOW_MODE, 1);
    } else {
        SetAnimBgAttribute(3, BG_ANIM_SCREEN_SIZE, 1);
        SetAnimBgAttribute(3, BG_ANIM_AREA_OVERFLOW_MODE, 0);
    }
}
pub fn Trade_MoveSelectedMonToTarget(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    InitSpriteDataForLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearFixedPointIconFrame));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub fn InitSpriteDataForLinearTranslation(sprite: &crate::global::Global<Sprite>) {
    let x: i16 = (crate::gl!(sprite.data[2]) - crate::gl!(sprite.data[1])) << 8;
    let y: i16 = (crate::gl!(sprite.data[4]) - crate::gl!(sprite.data[3])) << 8;
    crate::gl!(sprite.data[1] = div_i32(x as i32, crate::gl!(sprite.data[0]) as i32) as i16);
    crate::gl!(sprite.data[2] = div_i32(y as i32, crate::gl!(sprite.data[0]) as i32) as i16);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[3] = 0);
}
pub fn InitAnimLinearTranslation(sprite: &crate::global::Global<Sprite>) {
    let x: i32 = crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32;
    let y: i32 = crate::gl!(sprite.data[4]) as i32 - crate::gl!(sprite.data[3]) as i32;
    let movingLeft: u8 = (x < 0) as u8;
    let movingUp: u8 = (y < 0) as u8;
    let mut xDelta: u16 = ((if x < 0 { -x } else { x }) as u16) << 8;
    let mut yDelta: u16 = ((if y < 0 { -y } else { y }) as u16) << 8;
    xDelta = div_i32(xDelta as i32, crate::gl!(sprite.data[0]) as i32) as u16;
    yDelta = div_i32(yDelta as i32, crate::gl!(sprite.data[0]) as i32) as u16;
    if movingLeft != 0 {
        xDelta |= 1;
    } else {
        xDelta &= 65534;
    }
    if movingUp != 0 {
        yDelta |= 1;
    } else {
        yDelta &= 65534;
    }
    crate::gl!(sprite.data[1] = xDelta as i16);
    crate::gl!(sprite.data[2] = yDelta as i16);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[3] = 0);
}
pub fn StartAnimLinearTranslation(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimTranslateLinear_WithFollowup));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
fn StartAnimLinearTranslation_SetCornerVecX(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimTranslateLinear_WithFollowup_SetCornerVecX));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub fn AnimTranslateLinear(sprite: &crate::global::Global<Sprite>) -> u8 {
    if crate::gl!(sprite.data[0]) == 0 {
        return TRUE;
    }
    let v1: u16 = crate::gl!(sprite.data[1]) as u16;
    let v2: u16 = crate::gl!(sprite.data[2]) as u16;
    let mut x: u16 = crate::gl!(sprite.data[3]) as u16;
    let mut y: u16 = crate::gl!(sprite.data[4]) as u16;
    x += v1;
    y += v2;
    if v1 as i32 & 1 != 0 {
        crate::gl!(sprite.x2 = -((x >> 8) as i16));
    } else {
        crate::gl!(sprite.x2 = (x >> 8) as i16);
    }
    if v2 as i32 & 1 != 0 {
        crate::gl!(sprite.y2 = -((y >> 8) as i16));
    } else {
        crate::gl!(sprite.y2 = (y >> 8) as i16);
    }
    crate::gl!(sprite.data[3] = x as i16);
    crate::gl!(sprite.data[4] = y as i16);
    crate::gl!(sprite.data[0] -= 1);
    FALSE
}
pub fn AnimTranslateLinear_WithFollowup(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        SetCallbackToStoredInData6(sprite);
    }
}
pub(crate) fn AnimTranslateLinear_WithFollowup_SetCornerVecX(
    sprite: &crate::global::Global<Sprite>,
) {
    AnimSetCenterToCornerVecX(sprite);
    if AnimTranslateLinear(sprite) != 0 {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn InitAnimLinearTranslationWithSpeed(sprite: &crate::global::Global<Sprite>) {
    let v1: i32 = (if (crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32) < 0 {
        -(crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32)
    } else {
        crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32
    }) << 8;
    crate::gl!(sprite.data[0] = div_i32(v1, crate::gl!(sprite.data[0]) as i32) as i16);
    InitAnimLinearTranslation(sprite);
}
pub fn InitAnimLinearTranslationWithSpeedAndPos(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    InitAnimLinearTranslationWithSpeed(sprite);
    crate::gl!(sprite.callback = Some(AnimTranslateLinear_WithFollowup));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
fn InitAnimFastLinearTranslation(sprite: &crate::global::Global<Sprite>) {
    let xDiff: i32 = crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32;
    let yDiff: i32 = crate::gl!(sprite.data[4]) as i32 - crate::gl!(sprite.data[3]) as i32;
    let x_sign: u8 = (xDiff < 0) as u8;
    let y_sign: u8 = (yDiff < 0) as u8;
    let mut x2: u16 = ((if xDiff < 0 { -xDiff } else { xDiff }) as u16) << 4;
    let mut y2: u16 = ((if yDiff < 0 { -yDiff } else { yDiff }) as u16) << 4;
    x2 = div_i32(x2 as i32, crate::gl!(sprite.data[0]) as i32) as u16;
    y2 = div_i32(y2 as i32, crate::gl!(sprite.data[0]) as i32) as u16;
    if x_sign != 0 {
        x2 |= 1;
    } else {
        x2 &= 65534;
    }
    if y_sign != 0 {
        y2 |= 1;
    } else {
        y2 &= 65534;
    }
    crate::gl!(sprite.data[1] = x2 as i16);
    crate::gl!(sprite.data[2] = y2 as i16);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[3] = 0);
}
pub fn InitAndRunAnimFastLinearTranslation(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    InitAnimFastLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimFastTranslateLinearWaitEnd));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub fn AnimFastTranslateLinear(sprite: &crate::global::Global<Sprite>) -> u8 {
    if crate::gl!(sprite.data[0]) == 0 {
        return TRUE;
    }
    let v1: u16 = crate::gl!(sprite.data[1]) as u16;
    let v2: u16 = crate::gl!(sprite.data[2]) as u16;
    let mut x: u16 = crate::gl!(sprite.data[3]) as u16;
    let mut y: u16 = crate::gl!(sprite.data[4]) as u16;
    x += v1;
    y += v2;
    if v1 as i32 & 1 != 0 {
        crate::gl!(sprite.x2 = -((x >> 4) as i16));
    } else {
        crate::gl!(sprite.x2 = (x >> 4) as i16);
    }
    if v2 as i32 & 1 != 0 {
        crate::gl!(sprite.y2 = -((y >> 4) as i16));
    } else {
        crate::gl!(sprite.y2 = (y >> 4) as i16);
    }
    crate::gl!(sprite.data[3] = x as i16);
    crate::gl!(sprite.data[4] = y as i16);
    crate::gl!(sprite.data[0] -= 1);
    FALSE
}
pub(crate) fn AnimFastTranslateLinearWaitEnd(sprite: &crate::global::Global<Sprite>) {
    if AnimFastTranslateLinear(sprite) != 0 {
        SetCallbackToStoredInData6(sprite);
    }
}
pub fn InitAnimFastLinearTranslationWithSpeed(sprite: &crate::global::Global<Sprite>) {
    let xDiff: i32 = (if (crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32) < 0
    {
        -(crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32)
    } else {
        crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[1]) as i32
    }) << 4;
    crate::gl!(sprite.data[0] = div_i32(xDiff, crate::gl!(sprite.data[0]) as i32) as i16);
    InitAnimFastLinearTranslation(sprite);
}
pub fn InitAnimFastLinearTranslationWithSpeedAndPos(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    InitAnimFastLinearTranslationWithSpeed(sprite);
    crate::gl!(sprite.callback = Some(AnimFastTranslateLinearWaitEnd));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub fn SetSpriteRotScale(spriteId: u8, xScale: i16, yScale: i16, rotation: u16) {
    let mut src: ObjAffineSrcData = zeroed();
    let mut matrix: OamMatrix = zeroed();
    src.xScale = xScale;
    src.yScale = yScale;
    src.rotation = rotation;
    if ShouldRotScaleSpeciesBeFlipped() != 0 {
        src.xScale = -src.xScale;
    }
    let i: i32 = crate::gl!(gSprites[spriteId].oam.matrixNum()) as i32;
    ObjAffineSet(
        crate::global::lend(&mut src),
        crate::global::Loan::of(&mut matrix).cast(),
        1,
        2,
    );
    crate::gl!((crate::global::oam_matrices())[i].a = matrix.a);
    crate::gl!((crate::global::oam_matrices())[i].b = matrix.b);
    crate::gl!((crate::global::oam_matrices())[i].c = matrix.c);
    crate::gl!((crate::global::oam_matrices())[i].d = matrix.d);
}
fn ShouldRotScaleSpeciesBeFlipped() -> u8 {
    if IsContest() != 0 {
        if ({
            let gl_i6 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
            crate::gl!(gSprites[gl_i6].data[2])
        }) == SPECIES_UNOWN as i16
        {
            return FALSE;
        } else {
            return TRUE;
        }
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn PrepareBattlerSpriteForRotScale(spriteId: u8, objMode: u8) {
    let battler: u8 = crate::gl!(gSprites[spriteId].data[0]) as u8;
    if IsContest() != 0 || IsBattlerSpriteVisible(battler) != 0 {
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
    }
    crate::gl!(gSprites[spriteId].oam.set_objMode(objMode as u32));
    crate::gl!(gSprites[spriteId].set_affineAnimPaused(TRUE));
    if IsContest() == 0 && crate::gl!(gSprites[spriteId].oam.affineMode()) == 0 {
        crate::gl!(gSprites[spriteId].oam.set_matrixNum(
            crate::gl!(((*gBattleSpritesDataPtr.r().as_ptr())
                    .healthBoxesData
                    .at(battler).r()).matrixNum) as u32,
        ));
    }
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
    CalcCenterToCornerVec(
        crate::gl!(&gSprites[spriteId]),
        crate::gl!(gSprites[spriteId].oam.shape()) as u8,
        crate::gl!(gSprites[spriteId].oam.size()) as u8,
        crate::gl!(gSprites[spriteId].oam.affineMode()) as u8,
    );
}
pub fn ResetSpriteRotScale(spriteId: u8) {
    SetSpriteRotScale(spriteId, 0x100, 0x100, 0);
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_NORMAL as u32));
    crate::gl!(gSprites[spriteId].set_affineAnimPaused(FALSE));
    CalcCenterToCornerVec(
        crate::gl!(&gSprites[spriteId]),
        crate::gl!(gSprites[spriteId].oam.shape()) as u8,
        crate::gl!(gSprites[spriteId].oam.size()) as u8,
        crate::gl!(gSprites[spriteId].oam.affineMode()) as u8,
    );
}
pub fn SetBattlerSpriteYOffsetFromRotation(spriteId: u8) {
    let matrixNum: u16 = crate::gl!(gSprites[spriteId].oam.matrixNum()) as u16;
    let mut c: i16 = crate::gl!((crate::global::oam_matrices())[matrixNum].c);
    if c < 0 {
        c = -c;
    }
    crate::gl!(gSprites[spriteId].y2 = c >> 3);
}
pub fn TrySetSpriteRotScale(
    sprite: &crate::global::Global<Sprite>,
    recalcCenterVector: u8,
    xScale: i16,
    yScale: i16,
    rotation: u16,
) {
    let mut i: i32 = 0;
    let mut src: ObjAffineSrcData = zeroed();
    let mut matrix: OamMatrix = zeroed();
    if crate::gl!(sprite.oam.affineMode()) & 1 != 0 {
        crate::gl!(sprite.set_affineAnimPaused(TRUE));
        if recalcCenterVector != 0 {
            CalcCenterToCornerVec(
                sprite,
                crate::gl!(sprite.oam.shape()) as u8,
                crate::gl!(sprite.oam.size()) as u8,
                crate::gl!(sprite.oam.affineMode()) as u8,
            );
        }
        src.xScale = xScale;
        src.yScale = yScale;
        src.rotation = rotation;
        if ShouldRotScaleSpeciesBeFlipped() != 0 {
            src.xScale = -src.xScale;
        }
        i = crate::gl!(sprite.oam.matrixNum()) as i32;
        ObjAffineSet(
            crate::global::lend(&mut src),
            crate::global::Loan::of(&mut matrix).cast(),
            1,
            2,
        );
        crate::gl!((crate::global::oam_matrices())[i].a = matrix.a);
        crate::gl!((crate::global::oam_matrices())[i].b = matrix.b);
        crate::gl!((crate::global::oam_matrices())[i].c = matrix.c);
        crate::gl!((crate::global::oam_matrices())[i].d = matrix.d);
    }
}
pub fn ResetSpriteRotScale_PreserveAffine(sprite: &crate::global::Global<Sprite>) {
    TrySetSpriteRotScale(sprite, TRUE, 0x100, 0x100, 0);
    crate::gl!(sprite.set_affineAnimPaused(FALSE));
    CalcCenterToCornerVec(
        sprite,
        crate::gl!(sprite.oam.shape()) as u8,
        crate::gl!(sprite.oam.size()) as u8,
        crate::gl!(sprite.oam.affineMode()) as u8,
    );
}
fn ArcTan2_(x: i16, y: i16) -> u16 {
    ArcTan2(x, y)
}
pub fn ArcTan2Neg(x: i16, y: i16) -> u16 {
    let var: u16 = ArcTan2_(x, y);
    var.wrapping_neg()
}
pub fn SetGrayscaleOrOriginalPalette(paletteNum: u16, restoreOriginalColor: u8) {
    let mut originalColor: &crate::global::Global<PlttData> = crate::global::nothing();
    let mut destColor: &crate::global::Global<PlttData> = crate::global::nothing();
    let mut average: u16 = 0;
    let paletteOffset: u16 = paletteNum * 16;
    if restoreOriginalColor == 0 {
        for i in 0..16i32 {
            originalColor = crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[paletteOffset as i32 + i]),
            )
            .seen();
            average = crate::gl!(originalColor.r())
                + crate::gl!(originalColor.g())
                + crate::gl!(originalColor.b());
            average = (average as i32 / 3) as u16;
            destColor = crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferFaded;[paletteOffset as i32 + i]),
            )
            .seen();
            crate::gl!(destColor.set_r(average));
            crate::gl!(destColor.set_g(average));
            crate::gl!(destColor.set_b(average));
        }
    } else {
        CpuSet(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[paletteOffset]),
            )
            .cast(),
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferFaded;[paletteOffset]),
            )
            .cast(),
            0x4000008,
        );
    }
}
pub fn GetBattlePalettesMask(
    battleBackground: u8,
    attacker: u8,
    target: u8,
    attackerPartner: u8,
    targetPartner: u8,
    anim1: u8,
    anim2: u8,
) -> u32 {
    let mut selectedPalettes: u32 = 0;
    let mut shift: u32 = 0;
    if battleBackground != 0 {
        if IsContest() == 0 {
            selectedPalettes = 0xe;
        } else {
            selectedPalettes = shl_i32(1, GetBattleBgPaletteNum() as u32) as u32;
        }
    }
    if attacker != 0 {
        shift = gBattleAnimAttacker.get() as u32 + 16;
        selectedPalettes |= shl_i32(1, shift) as u32;
    }
    if target != 0 {
        shift = gBattleAnimTarget.get() as u32 + 16;
        selectedPalettes |= shl_i32(1, shift) as u32;
    }
    if attackerPartner != 0 && IsBattlerSpriteVisible(gBattleAnimAttacker.get() ^ 2) != 0 {
        shift = (gBattleAnimAttacker.get() as u32 ^ 2) + 16;
        selectedPalettes |= shl_i32(1, shift) as u32;
    }
    if targetPartner != 0 && IsBattlerSpriteVisible(gBattleAnimTarget.get() ^ 2) != 0 {
        shift = (gBattleAnimTarget.get() as u32 ^ 2) + 16;
        selectedPalettes |= shl_i32(1, shift) as u32;
    }
    if anim1 != 0 {
        if IsContest() == 0 {
            selectedPalettes |= 256;
        } else {
            selectedPalettes |= 16384;
        }
    }
    if anim2 != 0 && IsContest() == 0 {
        selectedPalettes |= 512;
    }
    selectedPalettes
}
pub fn GetBattleMonSpritePalettesMask(
    playerLeft: u8,
    playerRight: u8,
    opponentLeft: u8,
    opponentRight: u8,
) -> u32 {
    let mut selectedPalettes: u32 = 0;
    let mut shift: u32 = 0;
    if IsContest() != 0 {
        if playerLeft != 0 {
            selectedPalettes |= 0x40000;
            return selectedPalettes;
        }
    } else {
        if playerLeft != 0
            && IsBattlerSpriteVisible(GetBattlerAtPosition(B_POSITION_PLAYER_LEFT)) != 0
        {
            selectedPalettes |=
                shl_i32(1, GetBattlerAtPosition(B_POSITION_PLAYER_LEFT) as u32 + 16) as u32;
        }
        if playerRight != 0
            && IsBattlerSpriteVisible(GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT)) != 0
        {
            shift = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT) as u32 + 16;
            selectedPalettes |= shl_i32(1, shift) as u32;
        }
        if opponentLeft != 0
            && IsBattlerSpriteVisible(GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT)) != 0
        {
            shift = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT) as u32 + 16;
            selectedPalettes |= shl_i32(1, shift) as u32;
        }
        if opponentRight != 0
            && IsBattlerSpriteVisible(GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT)) != 0
        {
            shift = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT) as u32 + 16;
            selectedPalettes |= shl_i32(1, shift) as u32;
        }
    }
    selectedPalettes
}
pub fn GetSpritePalIdxByBattler(battler: u8) -> u8 {
    battler
}
fn GetSpritePalIdxByPosition(position: u8) -> u8 {
    GetBattlerAtPosition(position)
}
pub fn AnimSpriteOnMonPos(sprite: &crate::global::Global<Sprite>) {
    let mut respectMonPicOffsets: u8 = 0;
    if crate::gl!(sprite.data[0]) == 0 {
        if crate::gl!(gBattleAnimArgs[3]) == 0 {
            respectMonPicOffsets = TRUE;
        } else {
            respectMonPicOffsets = FALSE;
        }
        if crate::gl!(gBattleAnimArgs[2]) == 0 {
            InitSpritePosToAnimAttacker(sprite, respectMonPicOffsets);
        } else {
            InitSpritePosToAnimTarget(sprite, respectMonPicOffsets);
        }
        crate::gl!(sprite.data[0] += 1);
    } else if crate::gl!(sprite.animEnded()) != 0 || crate::gl!(sprite.affineAnimEnded()) != 0 {
        DestroySpriteAndMatrix(sprite);
    }
}
pub fn TranslateAnimSpriteToTargetMonLocation(sprite: &crate::global::Global<Sprite>) {
    let mut respectMonPicOffsets: u8 = 0;
    let mut coordType: u8 = 0;
    if crate::gl!(gBattleAnimArgs[5]) as i32 & 0xff00 == 0 {
        respectMonPicOffsets = TRUE;
    } else {
        respectMonPicOffsets = FALSE;
    }
    if crate::gl!(gBattleAnimArgs[5]) as i32 & 0xff == 0 {
        coordType = BATTLER_COORD_Y_PIC_OFFSET;
    } else {
        coordType = BATTLER_COORD_Y;
    }
    InitSpritePosToAnimAttacker(sprite, respectMonPicOffsets);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), coordType) as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub fn AnimThrowProjectile(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[5]));
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimThrowProjectile_Step));
}
pub(crate) fn AnimThrowProjectile_Step(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub fn AnimTravelDiagonally(sprite: &crate::global::Global<Sprite>) {
    let mut respectMonPicOffsets: u8 = 0;
    let mut battler: u8 = 0;
    let mut coordType: u8 = 0;
    if crate::gl!(gBattleAnimArgs[6]) == 0 {
        respectMonPicOffsets = TRUE;
        coordType = BATTLER_COORD_Y_PIC_OFFSET;
    } else {
        respectMonPicOffsets = FALSE;
        coordType = BATTLER_COORD_Y;
    }
    if crate::gl!(gBattleAnimArgs[5]) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, respectMonPicOffsets);
        battler = gBattleAnimAttacker.get();
    } else {
        InitSpritePosToAnimTarget(sprite, respectMonPicOffsets);
        battler = gBattleAnimTarget.get();
    }
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    InitSpritePosToAnimTarget(sprite, respectMonPicOffsets);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(battler, coordType) as i16 + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub fn CloneBattlerSpriteWithBlend(animBattler: u8) -> i16 {
    let spriteId: u8 = GetAnimBattlerSpriteId(animBattler);
    if spriteId != SPRITE_NONE {
        for i in 0..(MAX_SPRITES as u16) {
            if crate::gl!(gSprites[i].inUse()) == 0 {
                crate::gl!(gSprites[i] = crate::gl!(gSprites[spriteId]));
                crate::gl!(gSprites[i].oam.set_objMode(ST_OAM_OBJ_BLEND));
                crate::gl!(gSprites[i].set_invisible(FALSE as u16));
                return i as i16;
            }
        }
    }
    -1
}
pub fn DestroySpriteWithActiveSheet(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_usingSheet(TRUE as u16));
    DestroySprite(sprite);
}
#[unsafe(no_mangle)]
pub fn AnimTask_AlphaFadeIn(taskId: u8) {
    let mut v1: i16 = 0;
    let mut v2: i16 = 0;
    if crate::gl!(gBattleAnimArgs[2]) > crate::gl!(gBattleAnimArgs[0]) {
        v2 = 1;
    }
    if crate::gl!(gBattleAnimArgs[2]) < crate::gl!(gBattleAnimArgs[0]) {
        v2 = -1;
    }
    if crate::gl!(gBattleAnimArgs[3]) > crate::gl!(gBattleAnimArgs[1]) {
        v1 = 1;
    }
    if crate::gl!(gBattleAnimArgs[3]) < crate::gl!(gBattleAnimArgs[1]) {
        v1 = -1;
    }
    task_set(taskId, 0, 0);
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[4]));
    task_set(taskId, 2, 0);
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[0]));
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 5, v2);
    task_set(taskId, 6, v1);
    task_set(taskId, 7, crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 8, crate::gl!(gBattleAnimArgs[3]));
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (crate::gl!(gBattleAnimArgs[1]) as u16) << 8 | crate::gl!(gBattleAnimArgs[0]) as u16,
    );
    task_set_func(taskId, Some(AnimTask_AlphaFadeIn_Step));
}
pub(crate) fn AnimTask_AlphaFadeIn_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if ({
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[0])
    }) > crate::gl!(task.data[1])
    {
        crate::gl!(task.data[0] = 0);
        if ({
            crate::gl!(task.data[2] += 1);
            crate::gl!(task.data[2])
        }) as i32
            & 1
            != 0
        {
            if crate::gl!(task.data[3]) != crate::gl!(task.data[7]) {
                crate::gl!(task.data[3] += crate::gl!(task.data[5]));
            }
        } else {
            if crate::gl!(task.data[4]) != crate::gl!(task.data[8]) {
                crate::gl!(task.data[4] += crate::gl!(task.data[6]));
            }
        }
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            (crate::gl!(task.data[4]) as u16) << 8 | crate::gl!(task.data[3]) as u16,
        );
        if crate::gl!(task.data[3]) == crate::gl!(task.data[7])
            && crate::gl!(task.data[4]) == crate::gl!(task.data[8])
        {
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_BlendMonInAndOut(task: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
    if spriteId == SPRITE_NONE {
        DestroyAnimVisualTask(task);
        return;
    }
    task_set(
        task,
        0,
        0x100 + crate::gl!(gSprites[spriteId].oam.paletteNum()) as i16 * 16 + 1,
    );
    AnimTask_BlendPalInAndOutSetup(crate::gl!(&gTasks[task]));
}
fn AnimTask_BlendPalInAndOutSetup(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[1] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(task.data[4] = 0);
    crate::gl!(task.data[5] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(task.data[6] = 0);
    crate::gl!(task.data[7] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(task.func = Some(AnimTask_BlendMonInAndOut_Step));
}
pub(crate) fn AnimTask_BlendMonInAndOut_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if ({
        crate::gl!(task.data[4] += 1);
        crate::gl!(task.data[4])
    }) >= crate::gl!(task.data[5])
    {
        crate::gl!(task.data[4] = 0);
        if crate::gl!(task.data[6]) == 0 {
            crate::gl!(task.data[2] += 1);
            BlendPalette(
                crate::gl!(task.data[0]) as u16,
                15,
                crate::gl!(task.data[2]) as u8,
                crate::gl!(task.data[1]) as u16,
            );
            if crate::gl!(task.data[2]) == crate::gl!(task.data[3]) {
                crate::gl!(task.data[6] = 1);
            }
        } else {
            crate::gl!(task.data[2] -= 1);
            BlendPalette(
                crate::gl!(task.data[0]) as u16,
                15,
                crate::gl!(task.data[2]) as u8,
                crate::gl!(task.data[1]) as u16,
            );
            if crate::gl!(task.data[2]) == 0 {
                if ({
                    crate::gl!(task.data[7] -= 1);
                    crate::gl!(task.data[7])
                }) != 0
                {
                    crate::gl!(task.data[4] = 0);
                    crate::gl!(task.data[6] = 0);
                } else {
                    DestroyAnimVisualTask(taskId);
                }
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_BlendPalInAndOutByTag(task: u8) {
    let palette: u8 = IndexOfSpritePaletteTag(crate::gl!(gBattleAnimArgs[0]) as u16);
    if palette == 0xff {
        DestroyAnimVisualTask(task);
        return;
    }
    task_set(task, 0, palette as i16 * 0x10 + 0x101);
    AnimTask_BlendPalInAndOutSetup(crate::gl!(&gTasks[task]));
}
pub fn PrepareAffineAnimInTaskData(
    task: &crate::global::Global<Task>,
    spriteId: u8,
    affineAnimCmds: crate::global::Loan<'_, AffineAnimCmd>,
) {
    crate::gl!(task.data[7] = 0);
    crate::gl!(task.data[8] = 0);
    crate::gl!(task.data[9] = 0);
    crate::gl!(task.data[15] = spriteId as i16);
    crate::gl!(task.data[10] = 0x100);
    crate::gl!(task.data[11] = 0x100);
    crate::gl!(task.data[12] = 0);
    StorePointerInVars(
        crate::global::Loan::to(crate::gl!(&task.data[13])),
        crate::global::Loan::to(crate::gl!(&task.data[14])),
        affineAnimCmds.cast(),
    );
    PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
}
pub fn RunAffineAnimFromTaskData(task: &crate::global::Global<Task>) -> u8 {
    sAnimTaskAffineAnim.follow(
        LoadPointerFromVars(crate::gl!(task.data[13]), crate::gl!(task.data[14]))
            .cast::<AffineAnimCmd>()
            .at(crate::gl!(task.data[7])),
    );
    'l1: {
        match crate::gl!((sAnimTaskAffineAnim.r()).r#type) {
            AFFINEANIMCMDTYPE_JUMP => {
                crate::gl!(task.data[7] = crate::gl!((sAnimTaskAffineAnim.r()).jump.target) as i16);
            }
            AFFINEANIMCMDTYPE_LOOP => {
                if crate::gl!((sAnimTaskAffineAnim.r()).r#loop.count) != 0 {
                    if crate::gl!(task.data[9]) != 0 {
                        if ({
                            crate::gl!(task.data[9] -= 1);
                            crate::gl!(task.data[9])
                        }) == 0
                        {
                            crate::gl!(task.data[7] += 1);
                            break 'l1;
                        }
                    } else {
                        crate::gl!(
                            task.data[9] = crate::gl!((sAnimTaskAffineAnim.r()).r#loop.count)
                        );
                    }
                    if crate::gl!(task.data[7]) == 0 {
                        break 'l1;
                    }
                    loop {
                        crate::gl!(task.data[7] -= 1);
                        sAnimTaskAffineAnim.follow(sAnimTaskAffineAnim.link().at(-1));
                        if crate::gl!((sAnimTaskAffineAnim.r()).r#type) == AFFINEANIMCMDTYPE_LOOP {
                            crate::gl!(task.data[7] += 1);
                            return TRUE;
                        }
                        if crate::gl!(task.data[7]) == 0 {
                            return TRUE;
                        }
                    }
                }
                crate::gl!(task.data[7] += 1);
            }
            AFFINEANIMCMDTYPE_END => {
                {
                    let gl_i7 = crate::gl!(task.data[15]);
                    crate::gl!(gSprites[gl_i7].y2 = 0)
                };
                ResetSpriteRotScale(crate::gl!(task.data[15]) as u8);
                return FALSE;
            }
            _ => {
                if crate::gl!((sAnimTaskAffineAnim.r()).frame.duration) == 0 {
                    crate::gl!(task.data[10] = crate::gl!((sAnimTaskAffineAnim.r()).frame.xScale));
                    crate::gl!(task.data[11] = crate::gl!((sAnimTaskAffineAnim.r()).frame.yScale));
                    crate::gl!(
                        task.data[12] = crate::gl!((sAnimTaskAffineAnim.r()).frame.rotation) as i16
                    );
                    crate::gl!(task.data[7] += 1);
                    sAnimTaskAffineAnim.follow(sAnimTaskAffineAnim.link().at(1));
                }
                crate::gl!(task.data[10] += crate::gl!((sAnimTaskAffineAnim.r()).frame.xScale));
                crate::gl!(task.data[11] += crate::gl!((sAnimTaskAffineAnim.r()).frame.yScale));
                crate::gl!(
                    task.data[12] += crate::gl!((sAnimTaskAffineAnim.r()).frame.rotation) as i16
                );
                SetSpriteRotScale(
                    crate::gl!(task.data[15]) as u8,
                    crate::gl!(task.data[10]),
                    crate::gl!(task.data[11]),
                    crate::gl!(task.data[12]) as u16,
                );
                SetBattlerSpriteYOffsetFromYScale(crate::gl!(task.data[15]) as u8);
                if ({
                    crate::gl!(task.data[8] += 1);
                    crate::gl!(task.data[8])
                }) >= crate::gl!((sAnimTaskAffineAnim.r()).frame.duration) as i16
                {
                    crate::gl!(task.data[8] = 0);
                    crate::gl!(task.data[7] += 1);
                }
            }
        }
    }
    TRUE
}
pub fn SetBattlerSpriteYOffsetFromYScale(spriteId: u8) {
    let var: i32 = MON_PIC_HEIGHT - GetBattlerYDeltaFromSpriteId(spriteId) as i32 * 2;
    let matrix: u16 = crate::gl!(gSprites[spriteId].oam.matrixNum()) as u16;
    let mut var2: i32 = if crate::gl!((crate::global::oam_matrices())[matrix].d) != 0 {
        div_i32(
            var << 8,
            crate::gl!((crate::global::oam_matrices())[matrix].d) as i32,
        )
    } else {
        0
    };
    if var2 > 128 {
        var2 = 128;
    }
    crate::gl!(gSprites[spriteId].y2 = ((var - var2) / 2) as i16);
}
pub fn SetBattlerSpriteYOffsetFromOtherYScale(spriteId: u8, otherSpriteId: u8) {
    let var: i32 = MON_PIC_HEIGHT - GetBattlerYDeltaFromSpriteId(otherSpriteId) as i32 * 2;
    let matrix: u16 = crate::gl!(gSprites[spriteId].oam.matrixNum()) as u16;
    let mut var2: i32 = if crate::gl!((crate::global::oam_matrices())[matrix].d) != 0 {
        div_i32(
            var << 8,
            crate::gl!((crate::global::oam_matrices())[matrix].d) as i32,
        )
    } else {
        0
    };
    if var2 > 128 {
        var2 = 128;
    }
    crate::gl!(gSprites[spriteId].y2 = ((var - var2) / 2) as i16);
}
fn GetBattlerYDeltaFromSpriteId(spriteId: u8) -> u16 {
    let mut spriteInfo: crate::global::Loan<'_, BattleSpriteInfo> = crate::global::Link::NULL;
    let battler: u8 = crate::gl!(gSprites[spriteId].data[0]) as u8;
    let mut species: u16 = 0;
    for i in 0..(MAX_BATTLERS_COUNT as u16) {
        if crate::gl!(gBattlerSpriteIds[i]) == spriteId {
            if IsContest() != 0 {
                species = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).species);
                return (*crate::c::view::<CArray<MonCoords, 0>, _>(
                    &crate::data::data_tables::gMonBackPicCoords,
                ))[species]
                    .y_offset as u16;
            } else {
                if GetBattlerSide(i as u8) == B_SIDE_PLAYER {
                    spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
                    if (*spriteInfo.at(battler)).transformSpecies == 0 {
                        species = GetMonData2(
                            crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[i])]),
                            MON_DATA_SPECIES,
                        ) as u16;
                    } else {
                        species = (*spriteInfo.at(battler)).transformSpecies;
                    }
                    if species == SPECIES_CASTFORM {
                        return sCastformBackSpriteYCoords[crate::gl!(gBattleMonForms[battler])]
                            as u16;
                    } else {
                        return (*crate::c::view::<CArray<MonCoords, 0>, _>(
                            &crate::data::data_tables::gMonBackPicCoords,
                        ))[species]
                            .y_offset as u16;
                    }
                } else {
                    spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
                    if (*spriteInfo.at(battler)).transformSpecies == 0 {
                        species = GetMonData2(
                            crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[i])]),
                            MON_DATA_SPECIES,
                        ) as u16;
                    } else {
                        species = (*spriteInfo.at(battler)).transformSpecies;
                    }
                    if species == SPECIES_CASTFORM {
                        return sCastformElevations[crate::gl!(gBattleMonForms[battler])] as u16;
                    } else {
                        return (*crate::c::view::<CArray<MonCoords, 0>, _>(
                            &crate::data::data_tables::gMonFrontPicCoords,
                        ))[species]
                            .y_offset as u16;
                    }
                }
            }
        }
    }
    MON_PIC_HEIGHT as u16
}
pub fn StorePointerInVars(
    mut lo: crate::global::Loan<'_, i16>,
    mut hi: crate::global::Loan<'_, i16>,
    ptr: crate::global::Loan<'_, u8>,
) {
    *lo = ptr.addr() as i32 as i16;
    *hi = (ptr.addr() as i32 >> 16) as i16;
}
pub fn LoadPointerFromVars(lo: i16, hi: i16) -> crate::global::Link<u8> {
    unsafe {
        crate::global::Link::new(
            ((lo as u16 as i32 | (hi as u16 as i32) << 16) as usize as *mut c_void).cast(),
        )
    }
}
pub fn PrepareEruptAnimTaskData(
    task: &crate::global::Global<Task>,
    spriteId: u8,
    xScaleStart: i16,
    yScaleStart: i16,
    xScaleEnd: i16,
    yScaleEnd: i16,
    duration: u16,
) {
    crate::gl!(task.data[8] = duration as i16);
    crate::gl!(task.data[15] = spriteId as i16);
    crate::gl!(task.data[9] = xScaleStart);
    crate::gl!(task.data[10] = yScaleStart);
    crate::gl!(task.data[13] = xScaleEnd);
    crate::gl!(task.data[14] = yScaleEnd);
    crate::gl!(
        task.data[11] = div_i32(xScaleEnd as i32 - xScaleStart as i32, duration as i32) as i16
    );
    crate::gl!(
        task.data[12] = div_i32(yScaleEnd as i32 - yScaleStart as i32, duration as i32) as i16
    );
}
pub fn UpdateEruptAnimTask(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[8]) == 0 {
        return 0;
    }
    if ({
        crate::gl!(task.data[8] -= 1);
        crate::gl!(task.data[8])
    }) != 0
    {
        crate::gl!(task.data[9] += crate::gl!(task.data[11]));
        crate::gl!(task.data[10] += crate::gl!(task.data[12]));
    } else {
        crate::gl!(task.data[9] = crate::gl!(task.data[13]));
        crate::gl!(task.data[10] = crate::gl!(task.data[14]));
    }
    SetSpriteRotScale(
        crate::gl!(task.data[15]) as u8,
        crate::gl!(task.data[9]),
        crate::gl!(task.data[10]),
        0,
    );
    if crate::gl!(task.data[8]) != 0 {
        SetBattlerSpriteYOffsetFromYScale(crate::gl!(task.data[15]) as u8);
    } else {
        {
            let gl_i8 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i8].y2 = 0)
        };
    }
    crate::gl!(task.data[8]) as u8
}
#[unsafe(no_mangle)]
pub fn AnimTask_GetFrustrationPowerLevel(taskId: u8) {
    let mut powerLevel: u16 = 0;
    if gAnimFriendship.get() <= 30 {
        powerLevel = 0;
    } else if gAnimFriendship.get() <= 100 {
        powerLevel = 1;
    } else if gAnimFriendship.get() <= 200 {
        powerLevel = 2;
    } else {
        powerLevel = 3;
    }
    crate::gl!(gBattleAnimArgs[7] = powerLevel as i16);
    DestroyAnimVisualTask(taskId);
}
fn SetPriorityForVisibleBattlers(priority: u8) {
    if IsBattlerSpriteVisible(gBattleAnimTarget.get()) != 0 {
        crate::gl!(
            gSprites[{
                let gl_i9 = gBattleAnimTarget.get();
                crate::gl!(gBattlerSpriteIds[gl_i9])
            }]
            .oam
            .set_priority(priority as u16)
        );
    }
    if IsBattlerSpriteVisible(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(
            gSprites[{
                let gl_i10 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i10])
            }]
            .oam
            .set_priority(priority as u16)
        );
    }
    if IsBattlerSpriteVisible(gBattleAnimTarget.get() ^ 2) != 0 {
        crate::gl!(
            gSprites[{
                let gl_i11 = gBattleAnimTarget.get() as i32 ^ 2;
                crate::gl!(gBattlerSpriteIds[gl_i11])
            }]
            .oam
            .set_priority(priority as u16)
        );
    }
    if IsBattlerSpriteVisible(gBattleAnimAttacker.get() ^ 2) != 0 {
        crate::gl!(
            gSprites[{
                let gl_i12 = gBattleAnimAttacker.get() as i32 ^ 2;
                crate::gl!(gBattlerSpriteIds[gl_i12])
            }]
            .oam
            .set_priority(priority as u16)
        );
    }
}
pub fn InitPrioritiesForVisibleBattlers() {
    let mut i: i32 = 0;
    while i < gBattlersCount.get() as i32 {
        if IsBattlerSpriteVisible(i as u8) != 0 {
            crate::gl!(
                gSprites[crate::gl!(gBattlerSpriteIds[i])].subpriority =
                    GetBattlerSpriteSubpriority(i as u8)
            );
            crate::gl!(
                gSprites[crate::gl!(gBattlerSpriteIds[i])]
                    .oam
                    .set_priority(2)
            );
        }
        i += 1;
    }
}
#[unsafe(no_mangle)]
pub fn GetBattlerSpriteSubpriority(battler: u8) -> u8 {
    let mut position: u8 = 0;
    let mut subpriority: u8 = 0;
    if IsContest() != 0 {
        if battler == 2 {
            return 30;
        } else {
            return 40;
        }
    } else {
        position = GetBattlerPosition(battler);
        if position == B_POSITION_PLAYER_LEFT {
            subpriority = 30;
        } else if position == B_POSITION_PLAYER_RIGHT {
            subpriority = 20;
        } else if position == B_POSITION_OPPONENT_LEFT {
            subpriority = 40;
        } else {
            subpriority = 50;
        }
    }
    subpriority
}
pub fn GetBattlerSpriteBGPriority(battler: u8) -> u8 {
    let position: u8 = GetBattlerPosition(battler);
    if IsContest() != 0 {
        return 2;
    } else if position == B_POSITION_PLAYER_LEFT || position == B_POSITION_OPPONENT_RIGHT {
        return GetAnimBgAttribute(2, BG_ANIM_PRIORITY) as u8;
    } else {
        return GetAnimBgAttribute(1, BG_ANIM_PRIORITY) as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetBattlerSpriteBGPriorityRank(battler: u8) -> u8 {
    if IsContest() == 0 {
        let position: u8 = GetBattlerPosition(battler);
        if position == B_POSITION_PLAYER_LEFT || position == B_POSITION_OPPONENT_RIGHT {
            return 2;
        } else {
            return 1;
        }
    }
    1
}
pub fn CreateAdditionalMonSpriteForMoveAnim(
    species: u16,
    isBackpic: u8,
    id: u8,
    x: i16,
    y: i16,
    subpriority: u8,
    personality: u32,
    trainerId: u32,
    battler: u32,
    ignoreDeoxysForm: u32,
) -> u8 {
    let mut spriteId: u8 = 0;
    let sheet: u16 =
        LoadSpriteSheet(crate::global::Rom::of(&sSpriteSheets_MoveEffectMons[id]).link());
    let palette: u16 = AllocSpritePalette(sSpriteTemplates_MoveEffectMons[id].paletteTag) as u16;
    if !gMonSpritesGfxPtr.link().is_null() && crate::gl!((gMonSpritesGfxPtr.r()).buffer).is_null() {
        crate::gl!((gMonSpritesGfxPtr.r()).buffer = crate::global::Link::<u16>::alloc_zeroed(8192));
    }
    if isBackpic == 0 {
        LoadCompressedPalette(
            GetMonSpritePalFromSpeciesAndPersonality(species, trainerId, personality),
            0x100 + palette * 16,
            32,
        );
        if ignoreDeoxysForm == TRUE as u32
            || ShouldIgnoreDeoxysForm(5, battler as u8) == TRUE
            || crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(battler)
                    .r())
                .transformSpecies
            ) != 0
        {
            LoadSpecialPokePic_DontHandleDeoxys(
                crate::global::Rom::of(
                    &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                        &crate::data::data_tables::gMonFrontPicTable,
                    ))[species],
                )
                .link()
                .r(),
                crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast(),
                species as i32,
                personality,
                TRUE,
            );
        } else {
            LoadSpecialPokePic_2(
                crate::global::Rom::of(
                    &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                        &crate::data::data_tables::gMonFrontPicTable,
                    ))[species],
                )
                .link()
                .r(),
                crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast(),
                species as i32,
                personality,
                TRUE,
            );
        }
    } else {
        LoadCompressedPalette(
            GetMonSpritePalFromSpeciesAndPersonality(species, trainerId, personality),
            0x100 + palette * 16,
            32,
        );
        if ignoreDeoxysForm == TRUE as u32
            || ShouldIgnoreDeoxysForm(5, battler as u8) == TRUE
            || crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(battler)
                    .r())
                .transformSpecies
            ) != 0
        {
            LoadSpecialPokePic_DontHandleDeoxys(
                crate::global::Rom::of(
                    &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                        &crate::data::data_tables::gMonBackPicTable,
                    ))[species],
                )
                .link()
                .r(),
                crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast(),
                species as i32,
                personality,
                FALSE,
            );
        } else {
            LoadSpecialPokePic_2(
                crate::global::Rom::of(
                    &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                        &crate::data::data_tables::gMonBackPicTable,
                    ))[species],
                )
                .link()
                .r(),
                crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast(),
                species as i32,
                personality,
                FALSE,
            );
        }
    }
    RequestDma3Copy(
        crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast(),
        crate::global::Link::<u8>::video((OBJ_VRAM0 + sheet as i32 * 0x20) as usize).cast(),
        MON_PIC_SIZE,
        1,
    );
    Free(crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast());
    crate::gl!((gMonSpritesGfxPtr.r()).buffer = crate::global::Link::NULL);
    if isBackpic == 0 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&sSpriteTemplates_MoveEffectMons[id]),
            x,
            y + (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gMonFrontPicCoords,
            ))[species]
                .y_offset as i16,
            subpriority,
        );
    } else {
        spriteId = CreateSprite(
            crate::global::Rom::of(&sSpriteTemplates_MoveEffectMons[id]),
            x,
            y + (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gMonBackPicCoords,
            ))[species]
                .y_offset as i16,
            subpriority,
        );
    }
    if IsContest() != 0 {
        crate::gl!(
            gSprites[spriteId].affineAnims = crate::global::Rom::of(
                &(*crate::global::Rom::of(
                    &crate::data::data_tables::gAffineAnims_BattleSpriteContest
                )
                .cast::<CArray<crate::global::Rom<AffineAnimCmd>, 0>>()
                .whole())[0]
            )
        );
        StartSpriteAffineAnim(crate::gl!(&gSprites[spriteId]), BATTLER_AFFINE_NORMAL);
    }
    spriteId
}
pub fn DestroySpriteAndFreeResources_(sprite: &crate::global::Global<Sprite>) {
    DestroySpriteAndFreeResources(sprite);
}
pub fn GetBattlerSpriteCoordAttr(battler: u8, attr: u8) -> i16 {
    let mut species: u16 = 0;
    let mut personality: u32 = 0;
    let mut letter: u16 = 0;
    let mut unownSpecies: u16 = 0;
    let mut ret: i32 = 0;
    let mut coords: &crate::global::Global<MonCoords> = crate::global::nothing();
    let mut spriteInfo: crate::global::Loan<'_, BattleSpriteInfo> = crate::global::Link::NULL;
    if IsContest() != 0 {
        if crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).hasTargetAnim()) != 0 {
            species = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).targetSpecies);
            personality =
                crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).targetPersonality);
        } else {
            species = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).species);
            personality =
                crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).personality);
        }
        if species == SPECIES_UNOWN {
            letter = (((personality & 0x03000000) >> 18
                | (personality & 0x00030000) >> 12
                | (personality & 0x00000300) >> 6
                | (personality & 0x00000003))
                % 28) as u16;
            if letter == 0 {
                unownSpecies = SPECIES_UNOWN;
            } else {
                unownSpecies = letter + SPECIES_UNOWN_B - 1;
            }
            coords = crate::global::Rom::of(
                &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                    &crate::data::data_tables::gMonBackPicCoords,
                ))[unownSpecies],
            )
            .link()
            .r();
        } else if species == SPECIES_CASTFORM {
            coords = crate::global::Rom::of(
                &gCastformFrontSpriteCoords[crate::gl!(gBattleMonForms[battler])],
            )
            .link()
            .r();
        } else if species <= SPECIES_EGG as u16 {
            coords = crate::global::Rom::of(
                &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                    &crate::data::data_tables::gMonBackPicCoords,
                ))[species],
            )
            .link()
            .r();
        } else {
            coords = crate::global::Rom::of(
                &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                    &crate::data::data_tables::gMonBackPicCoords,
                ))[0],
            )
            .link()
            .r();
        }
    } else {
        if GetBattlerSide(battler) == B_SIDE_PLAYER {
            spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
            if (*spriteInfo.at(battler)).transformSpecies == 0 {
                species = GetMonData2(
                    crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    MON_DATA_SPECIES,
                ) as u16;
                personality = GetMonData2(
                    crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    MON_DATA_PERSONALITY,
                );
            } else {
                species = (*spriteInfo.at(battler)).transformSpecies;
                personality = crate::gl!(gTransformedPersonalities[battler]);
            }
            if species == SPECIES_UNOWN {
                letter = (((personality & 0x03000000) >> 18
                    | (personality & 0x00030000) >> 12
                    | (personality & 0x00000300) >> 6
                    | (personality & 0x00000003))
                    % 28) as u16;
                if letter == 0 {
                    unownSpecies = SPECIES_UNOWN;
                } else {
                    unownSpecies = letter + SPECIES_UNOWN_B - 1;
                }
                coords = crate::global::Rom::of(
                    &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                        &crate::data::data_tables::gMonBackPicCoords,
                    ))[unownSpecies],
                )
                .link()
                .r();
            } else if species > NUM_SPECIES {
                coords = crate::global::Rom::of(
                    &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                        &crate::data::data_tables::gMonBackPicCoords,
                    ))[0],
                )
                .link()
                .r();
            } else {
                coords = crate::global::Rom::of(
                    &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                        &crate::data::data_tables::gMonBackPicCoords,
                    ))[species],
                )
                .link()
                .r();
            }
        } else {
            spriteInfo = crate::gl!((gBattleSpritesDataPtr.r()).battlerData);
            if (*spriteInfo.at(battler)).transformSpecies == 0 {
                species = GetMonData2(
                    crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    MON_DATA_SPECIES,
                ) as u16;
                personality = GetMonData2(
                    crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    MON_DATA_PERSONALITY,
                );
            } else {
                species = (*spriteInfo.at(battler)).transformSpecies;
                personality = crate::gl!(gTransformedPersonalities[battler]);
            }
            if species == SPECIES_UNOWN {
                letter = (((personality & 0x03000000) >> 18
                    | (personality & 0x00030000) >> 12
                    | (personality & 0x00000300) >> 6
                    | (personality & 0x00000003))
                    % 28) as u16;
                if letter == 0 {
                    unownSpecies = SPECIES_UNOWN;
                } else {
                    unownSpecies = letter + SPECIES_UNOWN_B - 1;
                }
                coords = crate::global::Rom::of(
                    &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                        &crate::data::data_tables::gMonFrontPicCoords,
                    ))[unownSpecies],
                )
                .link()
                .r();
            } else if species == SPECIES_CASTFORM {
                coords = crate::global::Rom::of(
                    &gCastformFrontSpriteCoords[crate::gl!(gBattleMonForms[battler])],
                )
                .link()
                .r();
            } else if species > NUM_SPECIES {
                coords = crate::global::Rom::of(
                    &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                        &crate::data::data_tables::gMonFrontPicCoords,
                    ))[0],
                )
                .link()
                .r();
            } else {
                coords = crate::global::Rom::of(
                    &(*crate::c::view::<CArray<MonCoords, 0>, _>(
                        &crate::data::data_tables::gMonFrontPicCoords,
                    ))[species],
                )
                .link()
                .r();
            }
        }
    }
    match attr {
        BATTLER_COORD_ATTR_HEIGHT => {
            return (crate::gl!(coords.size) as i16 & 0xF) * 8;
        }
        BATTLER_COORD_ATTR_WIDTH => {
            return (crate::gl!(coords.size) >> 4) as i16 * 8;
        }
        BATTLER_COORD_ATTR_LEFT => {
            return GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16
                - ((crate::gl!(coords.size) >> 4) as i32 * 8 / 2) as i16;
        }
        BATTLER_COORD_ATTR_RIGHT => {
            return GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16
                + ((crate::gl!(coords.size) >> 4) as i32 * 8 / 2) as i16;
        }
        BATTLER_COORD_ATTR_TOP => {
            return GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16
                - ((crate::gl!(coords.size) as i32 & 0xF) * 8 / 2) as i16;
        }
        BATTLER_COORD_ATTR_BOTTOM => {
            return GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16
                + ((crate::gl!(coords.size) as i32 & 0xF) * 8 / 2) as i16;
        }
        BATTLER_COORD_ATTR_RAW_BOTTOM => {
            ret = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as i32 + 31;
            return ret as i16 - crate::gl!(coords.y_offset) as i16;
        }
        _ => {
            return 0;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn SetAverageBattlerPositions(
    battler: u8,
    respectMonPicOffsets: u8,
    mut x: crate::global::Loan<'_, i16>,
    mut y: crate::global::Loan<'_, i16>,
) {
    let mut xCoordType: u8 = 0;
    let mut yCoordType: u8 = 0;
    let mut partnerX: i16 = 0;
    let mut partnerY: i16 = 0;
    if respectMonPicOffsets == 0 {
        xCoordType = BATTLER_COORD_X;
        yCoordType = BATTLER_COORD_Y;
    } else {
        xCoordType = BATTLER_COORD_X_2;
        yCoordType = BATTLER_COORD_Y_PIC_OFFSET;
    }
    let battlerX: i16 = GetBattlerSpriteCoord(battler, xCoordType) as i16;
    let battlerY: i16 = GetBattlerSpriteCoord(battler, yCoordType) as i16;
    if IsDoubleBattle() != 0 && IsContest() == 0 {
        partnerX = GetBattlerSpriteCoord(battler ^ 2, xCoordType) as i16;
        partnerY = GetBattlerSpriteCoord(battler ^ 2, yCoordType) as i16;
    } else {
        partnerX = battlerX;
        partnerY = battlerY;
    }
    *x = ((battlerX as i32 + partnerX as i32) / 2) as i16;
    *y = ((battlerY as i32 + partnerY as i32) / 2) as i16;
}
pub fn CreateInvisibleSpriteCopy(battler: i32, spriteId: u8, species: i32) -> u8 {
    let newSpriteId: u8 = CreateInvisibleSpriteWithCallback(Some(SpriteCallbackDummy));
    crate::gl!(gSprites[newSpriteId] = crate::gl!(gSprites[spriteId]));
    crate::gl!(gSprites[newSpriteId].set_usingSheet(TRUE as u16));
    crate::gl!(gSprites[newSpriteId].oam.set_priority(0));
    crate::gl!(gSprites[newSpriteId].oam.set_objMode(ST_OAM_OBJ_WINDOW));
    crate::gl!(
        gSprites[newSpriteId]
            .oam
            .set_tileNum(crate::gl!(gSprites[spriteId].oam.tileNum()))
    );
    crate::gl!(gSprites[newSpriteId].callback = Some(SpriteCallbackDummy));
    newSpriteId
}
pub fn AnimTranslateLinearAndFlicker_Flipped(sprite: &crate::global::Global<Sprite>) {
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(gBattleAnimArgs[3] = -crate::gl!(gBattleAnimArgs[3]));
        crate::gl!(sprite.set_hFlip(TRUE as u16));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[5]));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearAndFlicker));
}
pub fn AnimTranslateLinearAndFlicker(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(gBattleAnimArgs[3] *= -1);
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[5]));
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[6]) as u8);
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearAndFlicker));
}
pub fn AnimSpinningSparkle(sprite: &crate::global::Global<Sprite>) {
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
#[unsafe(no_mangle)]
pub fn AnimTask_AttackerPunchWithTrace(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[tBattlerSpriteId] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    crate::gl!(
        task.data[tMoveSpeed] = (if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            -8
        } else {
            8
        }) as i16
    );
    crate::gl!(task.data[tState] = 0);
    crate::gl!(task.data[tCounter] = 0);
    {
        let gl_i13 = crate::gl!(task.data[tBattlerSpriteId]);
        crate::gl!(gSprites[gl_i13].x2 -= crate::gl!(task.data[tBattlerSpriteId]))
    };
    crate::gl!(task.data[tPaletteNum] = AllocSpritePalette(ANIM_TAG_BENT_SPOON) as i16);
    crate::gl!(task.data[tNumTracesActive] = 0);
    let dest: u16 = (crate::gl!(task.data[tPaletteNum]) as u16 + 16) * 16;
    let src: u16 = (crate::gl!(
        gSprites[crate::gl!(task.data[tBattlerSpriteId])]
            .oam
            .paletteNum()
    ) + 16)
        * 16;
    crate::gl!(
        task.data[tPriority] = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) as i16
    );
    if crate::gl!(task.data[tPriority]) == 20 || crate::gl!(task.data[tPriority]) == 40 {
        crate::gl!(task.data[tPriority] = 2);
    } else {
        crate::gl!(task.data[tPriority] = 3);
    }
    CpuSet(
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[src])).cast(),
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferFaded;[dest])).cast(),
        0x4000008,
    );
    BlendPalette(
        dest,
        16,
        crate::gl!(gBattleAnimArgs[1]) as u8,
        crate::gl!(gBattleAnimArgs[0]) as u16,
    );
    crate::gl!(task.func = Some(AnimTask_AttackerPunchWithTrace_Step));
}
pub(crate) fn AnimTask_AttackerPunchWithTrace_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        0 => {
            CreateBattlerTrace(task, taskId);
            {
                let gl_i14 = crate::gl!(task.data[tBattlerSpriteId]);
                crate::gl!(gSprites[gl_i14].x2 += crate::gl!(task.data[tMoveSpeed]))
            };
            if ({
                crate::gl!(task.data[tCounter] += 1);
                crate::gl!(task.data[tCounter])
            }) == 5
            {
                crate::gl!(task.data[tCounter] -= 1);
                crate::gl!(task.data[tState] += 1);
            }
        }
        1 => {
            CreateBattlerTrace(task, taskId);
            {
                let gl_i15 = crate::gl!(task.data[tBattlerSpriteId]);
                crate::gl!(gSprites[gl_i15].x2 -= crate::gl!(task.data[tMoveSpeed]))
            };
            if ({
                crate::gl!(task.data[tCounter] -= 1);
                crate::gl!(task.data[tCounter])
            }) == 0
            {
                {
                    let gl_i16 = crate::gl!(task.data[tBattlerSpriteId]);
                    crate::gl!(gSprites[gl_i16].x2 = 0)
                };
                crate::gl!(task.data[tState] += 1);
            }
        }
        2 if crate::gl!(task.data[tNumTracesActive]) == 0 => {
            FreeSpritePaletteByTag(ANIM_TAG_BENT_SPOON);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn CreateBattlerTrace(task: &crate::global::Global<Task>, taskId: u8) {
    let spriteId: i16 = CloneBattlerSpriteWithBlend(0);
    if spriteId >= 0 {
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_priority(crate::gl!(task.data[tPriority]) as u16)
        );
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_paletteNum(crate::gl!(task.data[tPaletteNum]) as u16)
        );
        crate::gl!(gSprites[spriteId].data[0] = 8);
        {
            let gl_i17 = sTaskId;
            crate::gl!(gSprites[spriteId].data[gl_i17] = taskId as i16)
        };
        {
            let gl_i18 = sSpriteId;
            crate::gl!(gSprites[spriteId].data[gl_i18] = spriteId)
        };
        crate::gl!(
            gSprites[spriteId].x2 = ({
                let gl_i19 = crate::gl!(task.data[0]);
                crate::gl!(gSprites[gl_i19].x2)
            })
        );
        crate::gl!(gSprites[spriteId].callback = Some(AnimBattlerTrace));
        crate::gl!(task.data[tNumTracesActive] += 1);
    }
}
pub(crate) fn AnimBattlerTrace(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sActiveTime] -= 1);
        crate::gl!(sprite.data[sActiveTime])
    }) == 0
    {
        task_set(
            crate::gl!(sprite.data[sTaskId]),
            tNumTracesActive,
            task_get(crate::gl!(sprite.data[sTaskId]), tNumTracesActive) - 1,
        );
        DestroySpriteWithActiveSheet(sprite);
    }
}
pub fn AnimWeatherBallUp(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.data[0] = 5);
    } else {
        crate::gl!(sprite.data[0] = -10);
    }
    crate::gl!(sprite.data[1] = -40);
    crate::gl!(sprite.callback = Some(AnimWeatherBallUp_Step));
}
pub(crate) fn AnimWeatherBallUp_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) / 10);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[3]) / 10);
    if crate::gl!(sprite.data[1]) < -20 {
        crate::gl!(sprite.data[1] += 1);
    }
    if (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -32 {
        DestroyAnimSprite(sprite);
    }
}
pub fn AnimWeatherBallDown(sprite: &crate::global::Global<Sprite>) {
    let mut x: i32 = 0;
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[5]));
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        x = crate::gl!(gBattleAnimArgs[4]) as u16 as i32 + 30;
        crate::gl!(sprite.x += x as i16);
        crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[5]) - 20);
    } else {
        x = crate::gl!(gBattleAnimArgs[4]) as u16 as i32 - 30;
        crate::gl!(sprite.x += x as i16);
        crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[5]) - 80);
    }
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
