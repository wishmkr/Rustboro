//! Translated from `src/field_effect_helpers.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    unused_assignments,
    unused_variables
)]

use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_object_movement::{
    CreateCopySpriteAt, ElevationToPriority, GetFigure8XOffset, GetFigure8YOffset,
    GetObjectEventGraphicsInfo, GetObjectEventIdByLocalIdAndMap, GetObjectPaletteTag,
    LoadPlayerObjectReflectionPalette, LoadSpecialObjectReflectionPalette, MoveCoords,
    PatchObjectPalette, SetObjectSubpriorityByElevation, SetSpritePosToMapCoords,
    SetSpritePosToOffsetMapCoords, TryGetObjectEventIdByLocalIdAndMap,
    UpdateObjectEventSpriteInvisibility,
};
use crate::field_camera::CurrentMapDrawMetatileAt;
use crate::field_effect::{
    FieldEffectActiveListRemove, FieldEffectStart, FieldEffectStop, gFieldEffectArguments,
};
use crate::field_player_avatar::{gObjectEvents, gPlayerAvatar};
use crate::field_weather::UpdateSpritePaletteWithWeather;
use crate::fieldmap::{
    MapGridGetElevationAt, MapGridGetMetatileBehaviorAt, MapGridSetMetatileIdAt, gCamera,
};
use crate::gpu_regs::SetGpuReg;
use crate::metatile_behavior::{
    MetatileBehavior_GetBridgeType, MetatileBehavior_IsLongGrass, MetatileBehavior_IsPokeGrass,
    MetatileBehavior_IsReflective, MetatileBehavior_IsSurfableWaterOrUnderwater,
    MetatileBehavior_IsTallGrass,
};
use crate::sound::PlaySE;
#[allow(unused_imports)]
use crate::sprite::CreateSpriteAtEnd;
use crate::sprite::SeekSpriteAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::StartSpriteAnimIfDifferent;
use crate::sprite::gSprites;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// The C's names for task and sprite data slots.
const sBitfield: usize = 0;
const sElevation: usize = 0;
const sFinished: usize = 0;
const sJumpElevation: usize = 0;
const sReflectionObjEventId: usize = 0;
const sSpriteId: usize = 0;
const sWaitFldEff: usize = 0;
const sBobY: usize = 1;
const sEndTimer: usize = 1;
const sJumpFldEff: usize = 1;
const sMoveTimer: usize = 1;
const sPlayerOffset: usize = 1;
const sReflectionObjEventLocalId: usize = 1;
const sX: usize = 1;
const sPlayerObjId: usize = 2;
const sReflectionVerticalOffset: usize = 2;
const sMetatileId: usize = 3;
const sVelocity: usize = 3;
const sYOffset: usize = 3;
const sDelay: usize = 4;
const sStartY: usize = 4;
const sCounter: usize = 5;
const sCurrentMap: usize = 5;
const sIntervalIdx: usize = 5;
const sAnimCounter: usize = 6;
const sAnimState: usize = 7;
const sIsStillReflection: usize = 7;
const sObjectMoved: usize = 7;
const sReadyToEnd: usize = 7;
// Data tables (translate with cdata.py): sShadowEffectTemplateIds gShadowVerticalOffsets gFadeFootprintsTireTracksFuncs gAshFieldEffectFuncs sFigure8XOffsets sFigure8YOffsets

const OBJ_EVENT_PAL_TAG_NONE: u16 = 4607;

static gAshFieldEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Sprite>)>, 3>> =
    Table((&raw const crate::data::field_effect_helpers::gAshFieldEffectFuncs).cast());
static gFadeFootprintsTireTracksFuncs: Table<CArray<Option<fn(crate::global::Ref<Sprite>)>, 2>> =
    Table((&raw const crate::data::field_effect_helpers::gFadeFootprintsTireTracksFuncs).cast());
static gShadowVerticalOffsets: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::field_effect_helpers::gShadowVerticalOffsets).cast());
static sShadowEffectTemplateIds: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::field_effect_helpers::sShadowEffectTemplateIds).cast());

pub fn SetUpReflection(
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
    stillReflection: u8,
) {
    let reflectionSprite: &crate::global::Global<Sprite> = {
        let gl_i0 = CreateCopySpriteAt(sprite, crate::gl!(sprite.x), crate::gl!(sprite.y), 152);
        crate::gl!(&gSprites[gl_i0])
    };
    crate::gl!(reflectionSprite.callback = Some(UpdateObjectReflectionSprite));
    crate::gl!(reflectionSprite.oam.set_priority(3));
    crate::gl!(reflectionSprite.oam.set_paletteNum(
        (*crate::c::view::<CArray<u8, 0>, _>(
            &crate::data::event_object_movement::gReflectionEffectPaletteMap
        ))[crate::gl!(reflectionSprite.oam.paletteNum())] as u16,
    ));
    crate::gl!(reflectionSprite.set_usingSheet(TRUE as u16));
    crate::gl!(reflectionSprite.anims = crate::global::Rom::of(&crate::sprite::no_anims()[0]));
    StartSpriteAnim(reflectionSprite, 0);
    crate::gl!(
        reflectionSprite.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0])
    );
    crate::gl!(reflectionSprite.set_affineAnimBeginning(TRUE as u16));
    crate::gl!(reflectionSprite.set_subspriteMode(SUBSPRITES_OFF));
    crate::gl!(reflectionSprite.data[0] = crate::gl!(sprite.data[0]));
    crate::gl!(
        reflectionSprite.data[sReflectionObjEventLocalId] = crate::gl!(objectEvent.localId) as i16
    );
    crate::gl!(reflectionSprite.data[sIsStillReflection] = stillReflection as i16);
    LoadObjectReflectionPalette(objectEvent, reflectionSprite);
    if stillReflection == 0 {
        crate::gl!(reflectionSprite.oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    }
}
fn GetReflectionVerticalOffset(objectEvent: &crate::global::Global<ObjectEvent>) -> i16 {
    (*GetObjectEventGraphicsInfo(crate::gl!(objectEvent.graphicsId))).height - 2
}
fn LoadObjectReflectionPalette(
    objectEvent: &crate::global::Global<ObjectEvent>,
    reflectionSprite: &crate::global::Global<Sprite>,
) {
    let mut bridgeType: u8 = 0;
    let mut bridgeReflectionVerticalOffsets: CArray<u16, 3> = zeroed();
    bridgeReflectionVerticalOffsets[0] = 12;
    bridgeReflectionVerticalOffsets[1] = 28;
    bridgeReflectionVerticalOffsets[2] = 44;
    crate::gl!(reflectionSprite.data[sReflectionVerticalOffset] = 0);
    if (*GetObjectEventGraphicsInfo(crate::gl!(objectEvent.graphicsId)))
        .disableReflectionPaletteLoad()
        == 0
        && (({
            bridgeType =
                MetatileBehavior_GetBridgeType(crate::gl!(objectEvent.previousMetatileBehavior));
            bridgeType
        }) != 0
            || ({
                bridgeType =
                    MetatileBehavior_GetBridgeType(crate::gl!(objectEvent.currentMetatileBehavior));
                bridgeType
            }) != 0)
    {
        crate::gl!(
            reflectionSprite.data[sReflectionVerticalOffset] =
                bridgeReflectionVerticalOffsets[bridgeType as i32 - 1] as i16
        );
        LoadObjectHighBridgeReflectionPalette(
            objectEvent,
            crate::gl!(reflectionSprite.oam.paletteNum()) as u8,
        );
    } else {
        LoadObjectRegularReflectionPalette(
            objectEvent,
            crate::gl!(reflectionSprite.oam.paletteNum()) as u8,
        );
    }
}
fn LoadObjectRegularReflectionPalette(
    objectEvent: &crate::global::Global<ObjectEvent>,
    paletteIndex: u8,
) {
    let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
        (GetObjectEventGraphicsInfo(crate::gl!(objectEvent.graphicsId))).r();
    if crate::gl!(graphicsInfo.reflectionPaletteTag) != OBJ_EVENT_PAL_TAG_NONE {
        if crate::gl!(graphicsInfo.paletteSlot()) == PALSLOT_PLAYER {
            LoadPlayerObjectReflectionPalette(crate::gl!(graphicsInfo.paletteTag), paletteIndex);
        } else if crate::gl!(graphicsInfo.paletteSlot()) == PALSLOT_NPC_SPECIAL {
            LoadSpecialObjectReflectionPalette(crate::gl!(graphicsInfo.paletteTag), paletteIndex);
        } else {
            PatchObjectPalette(GetObjectPaletteTag(paletteIndex), paletteIndex);
        }
        UpdateSpritePaletteWithWeather(paletteIndex);
    }
}
fn LoadObjectHighBridgeReflectionPalette(
    objectEvent: &crate::global::Global<ObjectEvent>,
    paletteNum: u8,
) {
    let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
        (GetObjectEventGraphicsInfo(crate::gl!(objectEvent.graphicsId))).r();
    if crate::gl!(graphicsInfo.reflectionPaletteTag) != OBJ_EVENT_PAL_TAG_NONE {
        PatchObjectPalette(crate::gl!(graphicsInfo.reflectionPaletteTag), paletteNum);
        UpdateSpritePaletteWithWeather(paletteNum);
    }
}
pub(crate) fn UpdateObjectReflectionSprite(reflectionSprite: &crate::global::Global<Sprite>) {
    let objectEvent: &crate::global::Global<ObjectEvent> = {
        let gl_i0 = crate::gl!(reflectionSprite.data[sReflectionObjEventId]);
        crate::gl!(&gObjectEvents[gl_i0])
    };
    let mainSprite: &crate::global::Global<Sprite> = {
        let gl_i1 = crate::gl!(objectEvent.spriteId);
        crate::gl!(&gSprites[gl_i1])
    };
    if crate::gl!(objectEvent.active()) == 0
        || crate::gl!(objectEvent.hasReflection()) == 0
        || crate::gl!(objectEvent.localId) as i16
            != crate::gl!(reflectionSprite.data[sReflectionObjEventLocalId])
    {
        crate::gl!(reflectionSprite.set_inUse(FALSE as u16));
    } else {
        crate::gl!(reflectionSprite.oam.set_paletteNum(
            (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::data::event_object_movement::gReflectionEffectPaletteMap
            ))[crate::gl!(mainSprite.oam.paletteNum())] as u16,
        ));
        crate::gl!(
            reflectionSprite
                .oam
                .set_shape(crate::gl!(mainSprite.oam.shape()))
        );
        crate::gl!(
            reflectionSprite
                .oam
                .set_size(crate::gl!(mainSprite.oam.size()))
        );
        crate::gl!(
            reflectionSprite
                .oam
                .set_matrixNum(crate::gl!(mainSprite.oam.matrixNum()) | ST_OAM_VFLIP)
        );
        crate::gl!(
            reflectionSprite
                .oam
                .set_tileNum(crate::gl!(mainSprite.oam.tileNum()))
        );
        crate::gl!(reflectionSprite.subspriteTables = crate::gl!(mainSprite.subspriteTables));
        crate::gl!(
            reflectionSprite.set_subspriteTableNum(crate::gl!(mainSprite.subspriteTableNum()))
        );
        crate::gl!(reflectionSprite.set_invisible(crate::gl!(mainSprite.invisible())));
        crate::gl!(reflectionSprite.x = crate::gl!(mainSprite.x));
        crate::gl!(
            reflectionSprite.y = crate::gl!(mainSprite.y)
                + GetReflectionVerticalOffset(objectEvent)
                + crate::gl!(reflectionSprite.data[sReflectionVerticalOffset])
        );
        crate::gl!(reflectionSprite.centerToCornerVecX = crate::gl!(mainSprite.centerToCornerVecX));
        crate::gl!(reflectionSprite.centerToCornerVecY = crate::gl!(mainSprite.centerToCornerVecY));
        crate::gl!(reflectionSprite.x2 = crate::gl!(mainSprite.x2));
        crate::gl!(reflectionSprite.y2 = -crate::gl!(mainSprite.y2));
        crate::gl!(
            reflectionSprite.set_coordOffsetEnabled(crate::gl!(mainSprite.coordOffsetEnabled()))
        );
        if crate::gl!(objectEvent.hideReflection()) == TRUE as u32 {
            crate::gl!(reflectionSprite.set_invisible(TRUE as u16));
        }
        if crate::gl!(reflectionSprite.data[sIsStillReflection]) == FALSE as i16 {
            crate::gl!(reflectionSprite.oam.set_matrixNum(0));
            if crate::gl!(mainSprite.oam.matrixNum()) & ST_OAM_HFLIP != 0 {
                crate::gl!(reflectionSprite.oam.set_matrixNum(1));
            }
        }
    }
}
pub fn CreateWarpArrowSprite() -> u8 {
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[8].rom(),
        0,
        0,
        82,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.oam.set_priority(1));
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    spriteId
}
pub fn SetSpriteInvisible(spriteId: u8) {
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
}
pub fn ShowWarpArrowSprite(spriteId: u8, direction: u8, x: i16, y: i16) {
    let mut sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    if crate::gl!(sprite.invisible()) != 0
        || crate::gl!(sprite.data[0]) != x
        || crate::gl!(sprite.data[1]) != y
    {
        let mut x2: i16 = 0;
        let mut y2: i16 = 0;
        SetSpritePosToMapCoords(
            x,
            y,
            crate::global::Loan::of(&mut x2),
            crate::global::Loan::of(&mut y2),
        );
        sprite = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.x = x2 + 8);
        crate::gl!(sprite.y = y2 + 8);
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(sprite.data[0] = x);
        crate::gl!(sprite.data[1] = y);
        StartSpriteAnim(sprite, direction - 1);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_Shadow() -> u32 {
    let objectEventId: u8 = GetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
        (GetObjectEventGraphicsInfo(crate::gl!(gObjectEvents[objectEventId].graphicsId))).r();
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers
            [sShadowEffectTemplateIds[crate::gl!(graphicsInfo.shadowSize())]]
        .rom(),
        0,
        0,
        148,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(gSprites[spriteId].data[0] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(gSprites[spriteId].data[1] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(gSprites[spriteId].data[2] = crate::gl!(gFieldEffectArguments[2]) as i16);
        {
            let gl_v = (crate::gl!(graphicsInfo.height) >> 1)
                - gShadowVerticalOffsets[crate::gl!(graphicsInfo.shadowSize())] as i16;
            let gl_i2 = sYOffset;
            crate::gl!(gSprites[spriteId].data[gl_i2] = gl_v)
        };
    }
    0
}
pub fn UpdateShadowFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(sprite.data[0]) as u8,
        crate::gl!(sprite.data[1]) as u8,
        crate::gl!(sprite.data[2]) as u8,
        crate::global::Loan::of(&mut objectEventId),
    ) != 0
    {
        FieldEffectStop(sprite, FLDEFF_SHADOW);
    } else {
        let objectEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[objectEventId]);
        let linkedSprite: &crate::global::Global<Sprite> = {
            let gl_i3 = crate::gl!(objectEvent.spriteId);
            crate::gl!(&gSprites[gl_i3])
        };
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(linkedSprite.oam.priority()))
        );
        crate::gl!(sprite.x = crate::gl!(linkedSprite.x));
        crate::gl!(sprite.y = crate::gl!(linkedSprite.y) + crate::gl!(sprite.data[sYOffset]));
        if crate::gl!(objectEvent.active()) == 0
            || crate::gl!(objectEvent.hasShadow()) == 0
            || MetatileBehavior_IsPokeGrass(crate::gl!(objectEvent.currentMetatileBehavior)) != 0
            || MetatileBehavior_IsSurfableWaterOrUnderwater(crate::gl!(
                objectEvent.currentMetatileBehavior
            )) != 0
            || MetatileBehavior_IsSurfableWaterOrUnderwater(crate::gl!(
                objectEvent.previousMetatileBehavior
            )) != 0
            || MetatileBehavior_IsReflective(crate::gl!(objectEvent.currentMetatileBehavior)) != 0
            || MetatileBehavior_IsReflective(crate::gl!(objectEvent.previousMetatileBehavior)) != 0
        {
            FieldEffectStop(sprite, FLDEFF_SHADOW);
        }
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_TallGrass() -> u32 {
    let mut x: i16 = crate::gl!(gFieldEffectArguments[0]) as i16;
    let mut y: i16 = crate::gl!(gFieldEffectArguments[1]) as i16;
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[4].rom(),
        x,
        y,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sElevation] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[sX] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[3] = crate::gl!(gFieldEffectArguments[4]) as i16);
        crate::gl!(sprite.data[4] = crate::gl!(gFieldEffectArguments[5]) as i16);
        crate::gl!(sprite.data[sCurrentMap] = crate::gl!(gFieldEffectArguments[6]) as i16);
        if crate::gl!(gFieldEffectArguments[7]) != 0 {
            SeekSpriteAnim(sprite, 4);
        }
    }
    0
}
pub fn UpdateTallGrassFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    let mut mapNum: u8 = (crate::gl!(sprite.data[sCurrentMap]) >> 8) as u8;
    let mut mapGroup: u8 = crate::gl!(sprite.data[sCurrentMap]) as u8;
    if crate::gl!(gCamera.active()) != 0
        && (crate::gl!((crate::save_blocks::save1()).location.mapNum) as i32 != mapNum as i32
            || crate::gl!((crate::save_blocks::save1()).location.mapGroup) as i32
                != mapGroup as i32)
    {
        crate::gl!(sprite.data[sX] -= crate::gl!(gCamera.x) as i16);
        crate::gl!(sprite.data[2] -= crate::gl!(gCamera.y) as i16);
        crate::gl!(
            sprite.data[sCurrentMap] =
                (crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8 as i16) << 8
                    | crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8 as i16
        );
    }
    let localId: u8 = (crate::gl!(sprite.data[3]) >> 8) as u8;
    mapNum = crate::gl!(sprite.data[3]) as u8;
    mapGroup = crate::gl!(sprite.data[4]) as u8;
    let mut metatileBehavior: u8 = MapGridGetMetatileBehaviorAt(
        crate::gl!(sprite.data[sX]) as i32,
        crate::gl!(sprite.data[2]) as i32,
    ) as u8;
    if TryGetObjectEventIdByLocalIdAndMap(
        localId,
        mapNum,
        mapGroup,
        crate::global::Loan::of(&mut objectEventId),
    ) != 0
        || MetatileBehavior_IsTallGrass(metatileBehavior) == 0
        || crate::gl!(sprite.data[sObjectMoved]) != 0 && crate::gl!(sprite.animEnded()) != 0
    {
        FieldEffectStop(sprite, FLDEFF_TALL_GRASS);
    } else {
        let objectEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[objectEventId]);
        if (crate::gl!(objectEvent.currentCoords.x) != crate::gl!(sprite.data[sX])
            || crate::gl!(objectEvent.currentCoords.y) != crate::gl!(sprite.data[2]))
            && (crate::gl!(objectEvent.previousCoords.x) != crate::gl!(sprite.data[sX])
                || crate::gl!(objectEvent.previousCoords.y) != crate::gl!(sprite.data[2]))
        {
            crate::gl!(sprite.data[sObjectMoved] = TRUE as i16);
        }
        metatileBehavior = 0;
        if crate::gl!(sprite.animCmdIndex) == 0 {
            metatileBehavior = 4;
        }
        UpdateObjectEventSpriteInvisibility(sprite, FALSE);
        UpdateGrassFieldEffectSubpriority(
            sprite,
            crate::gl!(sprite.data[sElevation]) as u8,
            metatileBehavior,
        );
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_JumpTallGrass() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        12,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[10].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sJumpElevation] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[sJumpFldEff] = FLDEFF_JUMP_TALL_GRASS as i16);
    }
    0
}
pub fn FindTallGrassFieldEffectSpriteId(
    localId: u8,
    mapNum: u8,
    mapGroup: u8,
    x: i16,
    y: i16,
) -> u8 {
    for i in 0..MAX_SPRITES {
        if crate::gl!(gSprites[i].inUse()) != 0 {
            let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[i]);
            if crate::gl!(sprite.callback)
                == Some(UpdateTallGrassFieldEffect as fn(crate::global::Ref<Sprite>))
                && (x == crate::gl!(sprite.data[sX]) && y == crate::gl!(sprite.data[2]))
                && localId == (crate::gl!(sprite.data[3]) >> 8) as u8
                && mapNum as i32 == crate::gl!(sprite.data[3]) as i32 & 0xFF
                && mapGroup as i16 == crate::gl!(sprite.data[4])
            {
                return i;
            }
        }
    }
    MAX_SPRITES
}
#[unsafe(no_mangle)]
pub fn FldEff_LongGrass() -> u32 {
    let mut x: i16 = crate::gl!(gFieldEffectArguments[0]) as i16;
    let mut y: i16 = crate::gl!(gFieldEffectArguments[1]) as i16;
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[15].rom(),
        x,
        y,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite.oam.set_priority(
                ElevationToPriority(crate::gl!(gFieldEffectArguments[2]) as u8) as u16
            )
        );
        crate::gl!(sprite.data[sElevation] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[sX] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[3] = crate::gl!(gFieldEffectArguments[4]) as i16);
        crate::gl!(sprite.data[4] = crate::gl!(gFieldEffectArguments[5]) as i16);
        crate::gl!(sprite.data[sCurrentMap] = crate::gl!(gFieldEffectArguments[6]) as i16);
        if crate::gl!(gFieldEffectArguments[7]) != 0 {
            SeekSpriteAnim(sprite, 6);
        }
    }
    0
}
pub fn UpdateLongGrassFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    let mut mapNum: u8 = (crate::gl!(sprite.data[sCurrentMap]) >> 8) as u8;
    let mut mapGroup: u8 = crate::gl!(sprite.data[sCurrentMap]) as u8;
    if crate::gl!(gCamera.active()) != 0
        && (crate::gl!((crate::save_blocks::save1()).location.mapNum) as i32 != mapNum as i32
            || crate::gl!((crate::save_blocks::save1()).location.mapGroup) as i32
                != mapGroup as i32)
    {
        crate::gl!(sprite.data[sX] -= crate::gl!(gCamera.x) as i16);
        crate::gl!(sprite.data[2] -= crate::gl!(gCamera.y) as i16);
        crate::gl!(
            sprite.data[sCurrentMap] =
                (crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8 as i16) << 8
                    | crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8 as i16
        );
    }
    let localId: u8 = (crate::gl!(sprite.data[3]) >> 8) as u8;
    mapNum = crate::gl!(sprite.data[3]) as u8;
    mapGroup = crate::gl!(sprite.data[4]) as u8;
    let metatileBehavior: u8 = MapGridGetMetatileBehaviorAt(
        crate::gl!(sprite.data[sX]) as i32,
        crate::gl!(sprite.data[2]) as i32,
    ) as u8;
    if TryGetObjectEventIdByLocalIdAndMap(
        localId,
        mapNum,
        mapGroup,
        crate::global::Loan::of(&mut objectEventId),
    ) != 0
        || MetatileBehavior_IsLongGrass(metatileBehavior) == 0
        || crate::gl!(sprite.data[sObjectMoved]) != 0 && crate::gl!(sprite.animEnded()) != 0
    {
        FieldEffectStop(sprite, FLDEFF_LONG_GRASS);
    } else {
        let objectEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[objectEventId]);
        if (crate::gl!(objectEvent.currentCoords.x) != crate::gl!(sprite.data[sX])
            || crate::gl!(objectEvent.currentCoords.y) != crate::gl!(sprite.data[2]))
            && (crate::gl!(objectEvent.previousCoords.x) != crate::gl!(sprite.data[sX])
                || crate::gl!(objectEvent.previousCoords.y) != crate::gl!(sprite.data[2]))
        {
            crate::gl!(sprite.data[sObjectMoved] = TRUE as i16);
        }
        UpdateObjectEventSpriteInvisibility(sprite, FALSE);
        UpdateGrassFieldEffectSubpriority(sprite, crate::gl!(sprite.data[sElevation]) as u8, 0);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_JumpLongGrass() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[16].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sJumpElevation] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[sJumpFldEff] = FLDEFF_JUMP_LONG_GRASS as i16);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_ShortGrass() -> u32 {
    let objectEventId: u8 = GetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[objectEventId]);
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[30].rom(),
        0,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.oam.set_priority(crate::gl!(
            gSprites[crate::gl!(objectEvent.spriteId)].oam.priority()
        )));
        crate::gl!(sprite.data[0] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[1] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(
            sprite.data[3] = {
                let gl_i4 = crate::gl!(objectEvent.spriteId);
                crate::gl!(gSprites[gl_i4].x)
            }
        );
        crate::gl!(
            sprite.data[4] = {
                let gl_i5 = crate::gl!(objectEvent.spriteId);
                crate::gl!(gSprites[gl_i5].y)
            }
        );
    }
    0
}
pub fn UpdateShortGrassFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(sprite.data[0]) as u8,
        crate::gl!(sprite.data[1]) as u8,
        crate::gl!(sprite.data[2]) as u8,
        crate::global::Loan::of(&mut objectEventId),
    ) != 0
        || crate::gl!(gObjectEvents[objectEventId].inShortGrass()) == 0
    {
        FieldEffectStop(sprite, FLDEFF_SHORT_GRASS);
    } else {
        let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
            (GetObjectEventGraphicsInfo(crate::gl!(gObjectEvents[objectEventId].graphicsId))).r();
        let linkedSprite: &crate::global::Global<Sprite> = {
            let gl_i6 = crate::gl!(gObjectEvents[objectEventId].spriteId);
            crate::gl!(&gSprites[gl_i6])
        };
        let parentY: i16 = crate::gl!(linkedSprite.y);
        let parentX: i16 = crate::gl!(linkedSprite.x);
        if parentX != crate::gl!(sprite.data[3]) || parentY != crate::gl!(sprite.data[4]) {
            crate::gl!(sprite.data[3] = parentX);
            crate::gl!(sprite.data[4] = parentY);
            if crate::gl!(sprite.animEnded()) != 0 {
                StartSpriteAnim(sprite, 0);
            }
        }
        crate::gl!(sprite.x = parentX);
        crate::gl!(sprite.y = parentY);
        crate::gl!(sprite.y2 = (crate::gl!(graphicsInfo.height) >> 1) - 8);
        crate::gl!(sprite.subpriority = crate::gl!(linkedSprite.subpriority) - 1);
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(linkedSprite.oam.priority()))
        );
        UpdateObjectEventSpriteInvisibility(sprite, crate::gl!(linkedSprite.invisible()) as u8);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_SandFootprints() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[11].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[7] = FLDEFF_SAND_FOOTPRINTS);
        StartSpriteAnim(sprite, crate::gl!(gFieldEffectArguments[4]) as u8);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_DeepSandFootprints() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[23].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[7] = FLDEFF_DEEP_SAND_FOOTPRINTS);
        StartSpriteAnim(sprite, crate::gl!(gFieldEffectArguments[4]) as u8);
    }
    spriteId as u32
}
#[unsafe(no_mangle)]
pub fn FldEff_BikeTireTracks() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[27].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[7] = FLDEFF_BIKE_TIRE_TRACKS as i16);
        StartSpriteAnim(sprite, crate::gl!(gFieldEffectArguments[4]) as u8);
    }
    spriteId as u32
}
pub fn UpdateFootprintsTireTracksFieldEffect(sprite: crate::global::Ref<Sprite>) {
    gFadeFootprintsTireTracksFuncs[crate::gl!(sprite.data[0])]
        .unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn FadeFootprintsTireTracks_Step0(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 40
    {
        crate::gl!(sprite.data[0] = 1);
    }
    UpdateObjectEventSpriteInvisibility(sprite, FALSE);
}
pub(crate) fn FadeFootprintsTireTracks_Step1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    crate::gl!(sprite.data[1] += 1);
    UpdateObjectEventSpriteInvisibility(sprite, crate::gl!(sprite.invisible()) as u8);
    if crate::gl!(sprite.data[1]) > 56 {
        FieldEffectStop(sprite, crate::gl!(sprite.data[7]) as u8);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_Splash() -> u32 {
    let objectEventId: u8 = GetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[objectEventId]);
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[13].rom(),
        0,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
            (GetObjectEventGraphicsInfo(crate::gl!(objectEvent.graphicsId))).r();
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        let linkedSprite: &crate::global::Global<Sprite> = {
            let gl_i7 = crate::gl!(objectEvent.spriteId);
            crate::gl!(&gSprites[gl_i7])
        };
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(linkedSprite.oam.priority()))
        );
        crate::gl!(sprite.data[0] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[1] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.y2 = (crate::gl!(graphicsInfo.height) >> 1) - 4);
        PlaySE(SE_PUDDLE);
    }
    0
}
pub fn UpdateSplashFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    if crate::gl!(sprite.animEnded()) != 0
        || TryGetObjectEventIdByLocalIdAndMap(
            crate::gl!(sprite.data[0]) as u8,
            crate::gl!(sprite.data[1]) as u8,
            crate::gl!(sprite.data[2]) as u8,
            crate::global::Loan::of(&mut objectEventId),
        ) != 0
    {
        FieldEffectStop(sprite, FLDEFF_SPLASH);
    } else {
        crate::gl!(
            sprite.x = {
                let gl_i8 = crate::gl!(gObjectEvents[objectEventId].spriteId);
                crate::gl!(gSprites[gl_i8].x)
            }
        );
        crate::gl!(
            sprite.y = {
                let gl_i9 = crate::gl!(gObjectEvents[objectEventId].spriteId);
                crate::gl!(gSprites[gl_i9].y)
            }
        );
        UpdateObjectEventSpriteInvisibility(sprite, FALSE);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_JumpSmallSplash() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        12,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[14].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sJumpElevation] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[sJumpFldEff] = FLDEFF_JUMP_SMALL_SPLASH as i16);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_JumpBigSplash() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[12].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sJumpElevation] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[sJumpFldEff] = FLDEFF_JUMP_BIG_SPLASH as i16);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_FeetInFlowingWater() -> u32 {
    let objectEventId: u8 = GetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[objectEventId]);
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[13].rom(),
        0,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
            (GetObjectEventGraphicsInfo(crate::gl!(objectEvent.graphicsId))).r();
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.callback = Some(UpdateFeetInFlowingWaterFieldEffect));
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.oam.set_priority(crate::gl!(
            gSprites[crate::gl!(objectEvent.spriteId)].oam.priority()
        )));
        crate::gl!(sprite.data[0] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[1] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[3] = -1);
        crate::gl!(sprite.data[4] = -1);
        crate::gl!(sprite.y2 = (crate::gl!(graphicsInfo.height) >> 1) - 4);
        StartSpriteAnim(sprite, 1);
    }
    0
}
pub(crate) fn UpdateFeetInFlowingWaterFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(sprite.data[0]) as u8,
        crate::gl!(sprite.data[1]) as u8,
        crate::gl!(sprite.data[2]) as u8,
        crate::global::Loan::of(&mut objectEventId),
    ) != 0
        || crate::gl!(gObjectEvents[objectEventId].inShallowFlowingWater()) == 0
    {
        FieldEffectStop(sprite, FLDEFF_FEET_IN_FLOWING_WATER);
    } else {
        let objectEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[objectEventId]);
        let linkedSprite: &crate::global::Global<Sprite> = {
            let gl_i10 = crate::gl!(objectEvent.spriteId);
            crate::gl!(&gSprites[gl_i10])
        };
        crate::gl!(sprite.x = crate::gl!(linkedSprite.x));
        crate::gl!(sprite.y = crate::gl!(linkedSprite.y));
        crate::gl!(sprite.subpriority = crate::gl!(linkedSprite.subpriority));
        UpdateObjectEventSpriteInvisibility(sprite, FALSE);
        if crate::gl!(objectEvent.currentCoords.x) != crate::gl!(sprite.data[3])
            || crate::gl!(objectEvent.currentCoords.y) != crate::gl!(sprite.data[4])
        {
            crate::gl!(sprite.data[3] = crate::gl!(objectEvent.currentCoords.x));
            crate::gl!(sprite.data[4] = crate::gl!(objectEvent.currentCoords.y));
            if crate::gl!(sprite.invisible()) == 0 {
                PlaySE(SE_PUDDLE);
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_Ripple() -> u32 {
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[5].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sWaitFldEff] = FLDEFF_RIPPLE as i16);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_HotSpringsWater() -> u32 {
    let objectEventId: u8 = GetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[objectEventId]);
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[31].rom(),
        0,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.oam.set_priority(crate::gl!(
            gSprites[crate::gl!(objectEvent.spriteId)].oam.priority()
        )));
        crate::gl!(sprite.data[0] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[1] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(
            sprite.data[3] = {
                let gl_i11 = crate::gl!(objectEvent.spriteId);
                crate::gl!(gSprites[gl_i11].x)
            }
        );
        crate::gl!(
            sprite.data[4] = {
                let gl_i12 = crate::gl!(objectEvent.spriteId);
                crate::gl!(gSprites[gl_i12].y)
            }
        );
    }
    0
}
pub fn UpdateHotSpringsWaterFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(sprite.data[0]) as u8,
        crate::gl!(sprite.data[1]) as u8,
        crate::gl!(sprite.data[2]) as u8,
        crate::global::Loan::of(&mut objectEventId),
    ) != 0
        || crate::gl!(gObjectEvents[objectEventId].inHotSprings()) == 0
    {
        FieldEffectStop(sprite, FLDEFF_HOT_SPRINGS_WATER);
    } else {
        let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
            (GetObjectEventGraphicsInfo(crate::gl!(gObjectEvents[objectEventId].graphicsId))).r();
        let linkedSprite: &crate::global::Global<Sprite> = {
            let gl_i13 = crate::gl!(gObjectEvents[objectEventId].spriteId);
            crate::gl!(&gSprites[gl_i13])
        };
        crate::gl!(sprite.x = crate::gl!(linkedSprite.x));
        crate::gl!(
            sprite.y = (crate::gl!(graphicsInfo.height) >> 1) + crate::gl!(linkedSprite.y) - 8
        );
        crate::gl!(sprite.subpriority = crate::gl!(linkedSprite.subpriority) - 1);
        UpdateObjectEventSpriteInvisibility(sprite, FALSE);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_UnusedGrass() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[17].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sWaitFldEff] = FLDEFF_UNUSED_GRASS);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_UnusedGrass2() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[18].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sWaitFldEff] = FLDEFF_UNUSED_GRASS_2);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_UnusedSand() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[19].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sWaitFldEff] = FLDEFF_UNUSED_SAND);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_WaterSurfacing() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[20].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sWaitFldEff] = FLDEFF_WATER_SURFACING);
    }
    0
}
pub fn StartAshFieldEffect(x: i16, y: i16, metatileId: u16, delay: i16) {
    crate::gl!(gFieldEffectArguments[0] = x as i32);
    crate::gl!(gFieldEffectArguments[1] = y as i32);
    crate::gl!(gFieldEffectArguments[2] = 82);
    crate::gl!(gFieldEffectArguments[3] = 1);
    crate::gl!(gFieldEffectArguments[4] = metatileId as i32);
    crate::gl!(gFieldEffectArguments[5] = delay as i32);
    FieldEffectStart(FLDEFF_ASH);
}
#[unsafe(no_mangle)]
pub fn FldEff_Ash() -> u32 {
    let mut x: i16 = crate::gl!(gFieldEffectArguments[0]) as i16;
    let mut y: i16 = crate::gl!(gFieldEffectArguments[1]) as i16;
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[6].rom(),
        x,
        y,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sX] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[sMetatileId] = crate::gl!(gFieldEffectArguments[4]) as i16);
        crate::gl!(sprite.data[sDelay] = crate::gl!(gFieldEffectArguments[5]) as i16);
    }
    0
}
pub fn UpdateAshFieldEffect(sprite: crate::global::Ref<Sprite>) {
    gAshFieldEffectFuncs[crate::gl!(sprite.data[0])].unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn UpdateAshFieldEffect_Wait(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.set_animPaused(TRUE));
    if ({
        crate::gl!(sprite.data[sDelay] -= 1);
        crate::gl!(sprite.data[sDelay])
    }) == 0
    {
        crate::gl!(sprite.data[0] = 1);
    }
}
pub(crate) fn UpdateAshFieldEffect_Show(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(FALSE as u16));
    crate::gl!(sprite.set_animPaused(FALSE));
    MapGridSetMetatileIdAt(
        crate::gl!(sprite.data[sX]) as i32,
        crate::gl!(sprite.data[2]) as i32,
        crate::gl!(sprite.data[sMetatileId]) as u16,
    );
    CurrentMapDrawMetatileAt(
        crate::gl!(sprite.data[sX]) as i32,
        crate::gl!(sprite.data[2]) as i32,
    );
    crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .set_triggerGroundEffectsOnMove(TRUE as u32)
    );
    crate::gl!(sprite.data[0] = 2);
}
pub(crate) fn UpdateAshFieldEffect_End(sprite: &crate::global::Global<Sprite>) {
    UpdateObjectEventSpriteInvisibility(sprite, FALSE);
    if crate::gl!(sprite.animEnded()) != 0 {
        FieldEffectStop(sprite, FLDEFF_ASH);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_SurfBlob() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[7].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        150,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.oam.set_paletteNum(0));
        crate::gl!(sprite.data[sPlayerObjId] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[sVelocity] = -1);
        crate::gl!(sprite.data[6] = -1);
        crate::gl!(sprite.data[7] = -1);
    }
    FieldEffectActiveListRemove(FLDEFF_SURF_BLOB);
    spriteId as u32
}
pub fn SetSurfBlob_BobState(spriteId: u8, state: u8) {
    {
        let gl_i14 = sBitfield;
        crate::gl!(
            gSprites[spriteId].data[gl_i14] = ({
                let gl_i15 = sBitfield;
                crate::gl!(gSprites[spriteId].data[gl_i15])
            }) & -16
                | state as i16 & 0xF
        )
    };
}
pub fn SetSurfBlob_DontSyncAnim(spriteId: u8, dontSync: u8) {
    {
        let gl_i16 = sBitfield;
        crate::gl!(
            gSprites[spriteId].data[gl_i16] = ({
                let gl_i17 = sBitfield;
                crate::gl!(gSprites[spriteId].data[gl_i17])
            }) & -241
                | (dontSync as i16 & 0xF) << 4
        )
    };
}
pub fn SetSurfBlob_PlayerOffset(spriteId: u8, hasOffset: u8, offset: i16) {
    {
        let gl_i18 = sBitfield;
        crate::gl!(
            gSprites[spriteId].data[gl_i18] = ({
                let gl_i19 = sBitfield;
                crate::gl!(gSprites[spriteId].data[gl_i19])
            }) & -3841
                | (hasOffset as i16 & 0xF) << 8
        )
    };
    {
        let gl_i20 = sPlayerOffset;
        crate::gl!(gSprites[spriteId].data[gl_i20] = offset)
    };
}
fn GetSurfBlob_BobState(sprite: &crate::global::Global<Sprite>) -> u8 {
    crate::gl!(sprite.data[sBitfield]) as u8 & 0xF
}
fn GetSurfBlob_DontSyncAnim(sprite: &crate::global::Global<Sprite>) -> u8 {
    ((crate::gl!(sprite.data[sBitfield]) as i32 & 0xF0) >> 4) as u8
}
fn GetSurfBlob_HasPlayerOffset(sprite: &crate::global::Global<Sprite>) -> u8 {
    ((crate::gl!(sprite.data[sBitfield]) as i32 & 0xF00) >> 8) as u8
}
pub fn UpdateSurfBlobFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let playerObj: &crate::global::Global<ObjectEvent> = {
        let gl_i1 = crate::gl!(sprite.data[sPlayerObjId]);
        crate::gl!(&gObjectEvents[gl_i1])
    };
    let playerSprite: &crate::global::Global<Sprite> = {
        let gl_i21 = crate::gl!(playerObj.spriteId);
        crate::gl!(&gSprites[gl_i21])
    };
    SynchronizeSurfAnim(playerObj, sprite);
    SynchronizeSurfPosition(playerObj, sprite);
    UpdateBobbingEffect(playerObj, playerSprite, sprite);
    crate::gl!(
        sprite
            .oam
            .set_priority(crate::gl!(playerSprite.oam.priority()))
    );
}
fn SynchronizeSurfAnim(
    playerObj: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) {
    let mut surfBlobDirectionAnims: CArray<u8, 9> = zeroed();
    surfBlobDirectionAnims[0] = 0;
    surfBlobDirectionAnims[1] = 0;
    surfBlobDirectionAnims[2] = 1;
    surfBlobDirectionAnims[3] = 2;
    surfBlobDirectionAnims[4] = 3;
    surfBlobDirectionAnims[5] = 0;
    surfBlobDirectionAnims[6] = 0;
    surfBlobDirectionAnims[7] = 1;
    surfBlobDirectionAnims[8] = 1;
    if GetSurfBlob_DontSyncAnim(sprite) == 0 {
        StartSpriteAnimIfDifferent(
            sprite,
            surfBlobDirectionAnims[crate::gl!(playerObj.movementDirection())],
        );
    }
}
pub fn SynchronizeSurfPosition(
    playerObj: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) {
    let mut i: u8 = 0;
    let mut x: i16 = crate::gl!(playerObj.currentCoords.x);
    let mut y: i16 = crate::gl!(playerObj.currentCoords.y);
    let spriteY: i32 = crate::gl!(sprite.y2) as i32;
    if spriteY == 0 && (x != crate::gl!(sprite.data[6]) || y != crate::gl!(sprite.data[7])) {
        crate::gl!(sprite.data[sIntervalIdx] = 0);
        crate::gl!(sprite.data[6] = x);
        crate::gl!(sprite.data[7] = y);
        i = DIR_SOUTH;
        while i <= DIR_EAST {
            MoveCoords(
                i,
                crate::global::Loan::of(&mut x),
                crate::global::Loan::of(&mut y),
            );
            if MapGridGetElevationAt(x as i32, y as i32) == ELEVATION_DEFAULT {
                crate::gl!(sprite.data[sIntervalIdx] += 1);
                break;
            }
            i += 1;
            x = crate::gl!(sprite.data[6]);
            y = crate::gl!(sprite.data[7]);
        }
    }
}
fn UpdateBobbingEffect(
    playerObj: &crate::global::Global<ObjectEvent>,
    playerSprite: &crate::global::Global<Sprite>,
    sprite: &crate::global::Global<Sprite>,
) {
    let intervals: CArray<u16, 2> = CArray([3, 7]);
    let bobState: u8 = GetSurfBlob_BobState(sprite);
    if bobState != BOB_NONE {
        if ({
            crate::gl!(sprite.data[4] += 1);
            crate::gl!(sprite.data[4])
        }) as u16 as i32
            & intervals[crate::gl!(sprite.data[sIntervalIdx])] as i32
            == 0
        {
            crate::gl!(sprite.y2 += crate::gl!(sprite.data[sVelocity]));
        }
        if crate::gl!(sprite.data[4]) as i32 & 15 == 0 {
            crate::gl!(sprite.data[sVelocity] = -crate::gl!(sprite.data[sVelocity]));
        }
        if bobState != BOB_JUST_MON {
            if GetSurfBlob_HasPlayerOffset(sprite) == 0 {
                crate::gl!(playerSprite.y2 = crate::gl!(sprite.y2));
            } else {
                crate::gl!(
                    playerSprite.y2 =
                        crate::gl!(sprite.data[sPlayerOffset]) + crate::gl!(sprite.y2)
                );
            }
            crate::gl!(sprite.x = crate::gl!(playerSprite.x));
            crate::gl!(sprite.y = crate::gl!(playerSprite.y) + 8);
        }
    }
}
pub fn StartUnderwaterSurfBlobBobbing(blobSpriteId: u8) -> u8 {
    let spriteId: u8 = CreateSpriteAtEnd(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(
                (&raw const (*(&raw const crate::sprite::gDummySpriteTemplate)
                    .cast::<SpriteTemplate>()))
                    .cast_mut(),
            )
        },
        0,
        0,
        255,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.callback = Some(SpriteCB_UnderwaterSurfBlob));
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.data[sSpriteId] = blobSpriteId as i16);
    crate::gl!(sprite.data[sBobY] = 1);
    spriteId
}
pub(crate) fn SpriteCB_UnderwaterSurfBlob(sprite: &crate::global::Global<Sprite>) {
    let blobSprite: &crate::global::Global<Sprite> = {
        let gl_i22 = crate::gl!(sprite.data[sSpriteId]);
        crate::gl!(&gSprites[gl_i22])
    };
    if ({
        let t1 = crate::gl!(sprite.data[2]);
        crate::gl!(sprite.data[2] += 1);
        t1
    }) as i32
        & 3
        == 0
    {
        crate::gl!(blobSprite.y2 += crate::gl!(sprite.data[sBobY]));
    }
    if crate::gl!(sprite.data[2]) as i32 & 15 == 0 {
        crate::gl!(sprite.data[sBobY] = -crate::gl!(sprite.data[sBobY]));
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_Dust() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        12,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[9].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.data[sJumpElevation] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(sprite.data[sJumpFldEff] = FLDEFF_DUST as i16);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_SandPile() -> u32 {
    let objectEventId: u8 = GetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[objectEventId]);
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[29].rom(),
        0,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
            (GetObjectEventGraphicsInfo(crate::gl!(objectEvent.graphicsId))).r();
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.oam.set_priority(crate::gl!(
            gSprites[crate::gl!(objectEvent.spriteId)].oam.priority()
        )));
        crate::gl!(sprite.data[0] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[1] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[2]) as i16);
        crate::gl!(
            sprite.data[3] = {
                let gl_i23 = crate::gl!(objectEvent.spriteId);
                crate::gl!(gSprites[gl_i23].x)
            }
        );
        crate::gl!(
            sprite.data[4] = {
                let gl_i24 = crate::gl!(objectEvent.spriteId);
                crate::gl!(gSprites[gl_i24].y)
            }
        );
        crate::gl!(sprite.y2 = (crate::gl!(graphicsInfo.height) >> 1) - 2);
        SeekSpriteAnim(sprite, 2);
    }
    0
}
pub fn UpdateSandPileFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(sprite.data[0]) as u8,
        crate::gl!(sprite.data[1]) as u8,
        crate::gl!(sprite.data[2]) as u8,
        crate::global::Loan::of(&mut objectEventId),
    ) != 0
        || crate::gl!(gObjectEvents[objectEventId].inSandPile()) == 0
    {
        FieldEffectStop(sprite, FLDEFF_SAND_PILE);
    } else {
        let parentY: i16 = {
            let gl_i25 = crate::gl!(gObjectEvents[objectEventId].spriteId);
            crate::gl!(gSprites[gl_i25].y)
        };
        let parentX: i16 = {
            let gl_i26 = crate::gl!(gObjectEvents[objectEventId].spriteId);
            crate::gl!(gSprites[gl_i26].x)
        };
        if parentX != crate::gl!(sprite.data[3]) || parentY != crate::gl!(sprite.data[4]) {
            crate::gl!(sprite.data[3] = parentX);
            crate::gl!(sprite.data[4] = parentY);
            if crate::gl!(sprite.animEnded()) != 0 {
                StartSpriteAnim(sprite, 0);
            }
        }
        crate::gl!(sprite.x = parentX);
        crate::gl!(sprite.y = parentY);
        crate::gl!(
            sprite.subpriority = {
                let gl_i27 = crate::gl!(gObjectEvents[objectEventId].spriteId);
                crate::gl!(gSprites[gl_i27].subpriority)
            }
        );
        UpdateObjectEventSpriteInvisibility(sprite, FALSE);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_Bubbles() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        0,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[34].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        82,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.oam.set_priority(1));
    }
    0
}
pub fn UpdateBubblesFieldEffect(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 128);
    crate::gl!(sprite.data[0] &= 256);
    crate::gl!(sprite.y -= crate::gl!(sprite.data[0]) >> 8);
    UpdateObjectEventSpriteInvisibility(sprite, FALSE);
    if crate::gl!(sprite.invisible()) != 0 || crate::gl!(sprite.animEnded()) != 0 {
        FieldEffectStop(sprite, FLDEFF_BUBBLES);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_BerryTreeGrowthSparkle() -> u32 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        4,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[22].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(
            sprite
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
        );
        crate::gl!(sprite.oam.set_paletteNum(5));
        crate::gl!(sprite.data[sWaitFldEff] = FLDEFF_BERRY_TREE_GROWTH_SPARKLE as i16);
    }
    0
}
#[unsafe(no_mangle)]
pub fn ShowTreeDisguiseFieldEffect() -> u32 {
    ShowDisguiseFieldEffect(FLDEFF_TREE_DISGUISE, FLDEFFOBJ_TREE_DISGUISE, 4)
}
#[unsafe(no_mangle)]
pub fn ShowMountainDisguiseFieldEffect() -> u32 {
    ShowDisguiseFieldEffect(FLDEFF_MOUNTAIN_DISGUISE, FLDEFFOBJ_MOUNTAIN_DISGUISE, 3)
}
#[unsafe(no_mangle)]
pub fn ShowSandDisguiseFieldEffect() -> u32 {
    ShowDisguiseFieldEffect(FLDEFF_SAND_DISGUISE, FLDEFFOBJ_SAND_DISGUISE, 2)
}
fn ShowDisguiseFieldEffect(fldEff: u8, fldEffObj: u8, paletteNum: u8) -> u32 {
    let mut spriteId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
        crate::global::Loan::of(&mut spriteId),
    ) != 0
    {
        FieldEffectActiveListRemove(fldEff);
        return MAX_SPRITES as u32;
    }
    spriteId = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[fldEffObj].rom(),
        0,
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.set_coordOffsetEnabled(crate::gl!(sprite.coordOffsetEnabled()) + 1));
        crate::gl!(sprite.oam.set_paletteNum(paletteNum as u16));
        crate::gl!(sprite.data[1] = fldEff as i16);
        crate::gl!(sprite.data[2] = crate::gl!(gFieldEffectArguments[0]) as i16);
        crate::gl!(sprite.data[3] = crate::gl!(gFieldEffectArguments[1]) as i16);
        crate::gl!(sprite.data[4] = crate::gl!(gFieldEffectArguments[2]) as i16);
    }
    spriteId as u32
}
pub fn UpdateDisguiseFieldEffect(sprite: &crate::global::Global<Sprite>) {
    let mut objectEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(sprite.data[2]) as u8,
        crate::gl!(sprite.data[3]) as u8,
        crate::gl!(sprite.data[4]) as u8,
        crate::global::Loan::of(&mut objectEventId),
    ) != 0
    {
        FieldEffectStop(sprite, crate::gl!(sprite.data[1]) as u8);
    }
    let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
        (GetObjectEventGraphicsInfo(crate::gl!(gObjectEvents[objectEventId].graphicsId))).r();
    let linkedSprite: &crate::global::Global<Sprite> = {
        let gl_i28 = crate::gl!(gObjectEvents[objectEventId].spriteId);
        crate::gl!(&gSprites[gl_i28])
    };
    crate::gl!(sprite.set_invisible(crate::gl!(linkedSprite.invisible())));
    crate::gl!(sprite.x = crate::gl!(linkedSprite.x));
    crate::gl!(sprite.y = (crate::gl!(graphicsInfo.height) >> 1) + crate::gl!(linkedSprite.y) - 16);
    crate::gl!(sprite.subpriority = crate::gl!(linkedSprite.subpriority) - 1);
    if crate::gl!(sprite.data[0]) == 1 {
        crate::gl!(sprite.data[0] += 1);
        StartSpriteAnim(sprite, 1);
    }
    if crate::gl!(sprite.data[0]) == 2 && crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.data[sReadyToEnd] = TRUE as i16);
    }
    if crate::gl!(sprite.data[0]) == 3 {
        FieldEffectStop(sprite, crate::gl!(sprite.data[1]) as u8);
    }
}
pub fn StartRevealDisguise(objectEvent: &crate::global::Global<ObjectEvent>) {
    if crate::gl!(objectEvent.directionSequenceIndex) == 1 {
        {
            let gl_i29 = crate::gl!(objectEvent.fieldEffectSpriteId);
            crate::gl!(gSprites[gl_i29].data[0] += 1)
        };
    }
}
pub fn UpdateRevealDisguise(objectEvent: &crate::global::Global<ObjectEvent>) -> u8 {
    if crate::gl!(objectEvent.directionSequenceIndex) == 2 {
        return TRUE;
    }
    if crate::gl!(objectEvent.directionSequenceIndex) == 0 {
        return TRUE;
    }
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i30 = crate::gl!(objectEvent.fieldEffectSpriteId);
        crate::gl!(&gSprites[gl_i30])
    };
    if crate::gl!(sprite.data[sReadyToEnd]) != 0 {
        crate::gl!(objectEvent.directionSequenceIndex = 2);
        crate::gl!(sprite.data[0] += 1);
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn FldEff_Sparkle() -> u32 {
    crate::gl!(gFieldEffectArguments[0] += MAP_OFFSET);
    crate::gl!(gFieldEffectArguments[1] += MAP_OFFSET);
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[35].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        82,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_priority(crate::gl!(gFieldEffectArguments[2]) as u16)
        );
        crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
    }
    0
}
pub fn UpdateSparkleFieldEffect(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sFinished]) == 0 && crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.data[sFinished] += 1);
    }
    if crate::gl!(sprite.data[sFinished]) != 0
        && ({
            crate::gl!(sprite.data[sEndTimer] += 1);
            crate::gl!(sprite.data[sEndTimer])
        }) > 34
    {
        FieldEffectStop(sprite, FLDEFF_SPARKLE);
    }
}
fn InitRayquazaForFigure8Anim(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sAnimCounter] = 0);
    crate::gl!(sprite.data[sAnimState] = 0);
}
fn AnimateRayquazaInFigure8(sprite: &crate::global::Global<Sprite>) -> u8 {
    let mut finished: u8 = FALSE;
    match crate::gl!(sprite.data[sAnimState]) {
        0 => {
            crate::gl!(sprite.x2 += GetFigure8XOffset(crate::gl!(sprite.data[sAnimCounter])));
            crate::gl!(sprite.y2 += GetFigure8YOffset(crate::gl!(sprite.data[sAnimCounter])));
        }
        1 => {
            crate::gl!(sprite.x2 -= GetFigure8XOffset(71 - crate::gl!(sprite.data[sAnimCounter])));
            crate::gl!(sprite.y2 += GetFigure8YOffset(71 - crate::gl!(sprite.data[sAnimCounter])));
        }
        2 => {
            crate::gl!(sprite.x2 -= GetFigure8XOffset(crate::gl!(sprite.data[sAnimCounter])));
            crate::gl!(sprite.y2 += GetFigure8YOffset(crate::gl!(sprite.data[sAnimCounter])));
        }
        3 => {
            crate::gl!(sprite.x2 += GetFigure8XOffset(71 - crate::gl!(sprite.data[sAnimCounter])));
            crate::gl!(sprite.y2 += GetFigure8YOffset(71 - crate::gl!(sprite.data[sAnimCounter])));
        }
        _ => {}
    }
    SetGpuReg(
        REG_OFFSET_BG0HOFS,
        (crate::gl!(sprite.x2) as u16).wrapping_neg(),
    );
    if ({
        crate::gl!(sprite.data[sAnimCounter] += 1);
        crate::gl!(sprite.data[sAnimCounter])
    }) == FIGURE_8_LENGTH
    {
        crate::gl!(sprite.data[sAnimCounter] = 0);
        crate::gl!(sprite.data[sAnimState] += 1);
    }
    if crate::gl!(sprite.data[sAnimState]) == 4 {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        finished = TRUE;
    }
    finished
}
pub fn UpdateRayquazaSpotlightEffect(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[2]) {
        0 => {
            SetGpuReg(
                REG_OFFSET_BG0VOFS,
                120 - (crate::gl!(sprite.data[0]) / 3) as u16,
            );
            if crate::gl!(sprite.data[0]) == 96 {
                for i in 0..3u8 {
                    for j in 12..18u8 {
                        *crate::global::Link::<u16>::video(0x600f800_usize as usize)
                            .at(i as i32 * 32 + j as i32) = 0xBFF4 + i as u16 * 6 + j as u16 + 1;
                    }
                }
            }
            if crate::gl!(sprite.data[0]) > 311 {
                crate::gl!(sprite.data[2] = 1);
                crate::gl!(sprite.data[0] = 0);
            }
        }
        1 => {
            crate::gl!(
                sprite.y = ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[0]) / 3]
                    >> 2)
                    + crate::gl!(sprite.data[sStartY])
            );
            if crate::gl!(sprite.data[0]) == 189 {
                crate::gl!(sprite.data[2] = 2);
                crate::gl!(sprite.data[sCounter] = 0);
                crate::gl!(sprite.data[0] = 0);
            }
        }
        2 => {
            if crate::gl!(sprite.data[0]) == 60 {
                crate::gl!(sprite.data[sCounter] += 1);
                crate::gl!(sprite.data[0] = 0);
            }
            if crate::gl!(sprite.data[sCounter]) == 7 {
                crate::gl!(sprite.data[sCounter] = 0);
                crate::gl!(sprite.data[2] = 3);
            }
        }
        3 => {
            if crate::gl!(sprite.y2) == 0 {
                crate::gl!(sprite.data[0] = 0);
                crate::gl!(sprite.data[2] += 1);
            }
            if crate::gl!(sprite.data[0]) == 5 {
                crate::gl!(sprite.data[0] = 0);
                if crate::gl!(sprite.y2) > 0 {
                    crate::gl!(sprite.y2 -= 1);
                } else {
                    crate::gl!(sprite.y2 += 1);
                }
            }
        }
        4 => {
            if crate::gl!(sprite.data[0]) == 60 {
                crate::gl!(sprite.data[2] = 5);
                crate::gl!(sprite.data[0] = 0);
                crate::gl!(sprite.data[sCounter] = 0);
            }
        }
        5 => {
            InitRayquazaForFigure8Anim(sprite);
            crate::gl!(sprite.data[2] = 6);
            crate::gl!(sprite.data[0] = 0);
        }
        6 => {
            if AnimateRayquazaInFigure8(sprite) != 0 {
                crate::gl!(sprite.data[0] = 0);
                if ({
                    crate::gl!(sprite.data[sCounter] += 1);
                    crate::gl!(sprite.data[sCounter])
                }) <= 2
                {
                    InitRayquazaForFigure8Anim(sprite);
                } else {
                    crate::gl!(sprite.data[sCounter] = 0);
                    crate::gl!(sprite.data[2] = 7);
                }
            }
        }
        7 => {
            if crate::gl!(sprite.data[0]) == 30 {
                crate::gl!(sprite.data[2] = 8);
                crate::gl!(sprite.data[0] = 0);
            }
        }
        8 => {
            for i in 0..15u8 {
                for j in 12..18u8 {
                    *crate::global::Link::<u16>::video(0x600f800_usize as usize)
                        .at(i as i32 * 32 + j as i32) = 0;
                }
            }
            SetGpuReg(REG_OFFSET_BG0VOFS, 0);
            FieldEffectStop(sprite, FLDEFF_RAYQUAZA_SPOTLIGHT);
        }
        _ => {}
    }
    if crate::gl!(sprite.data[2]) == 1 {
        if crate::gl!(sprite.data[sMoveTimer]) as i32 & 7 == 0 {
            crate::gl!(sprite.y2 += crate::gl!(sprite.data[sVelocity]));
        }
        if crate::gl!(sprite.data[sMoveTimer]) as i32 & 15 == 0 {
            crate::gl!(sprite.data[sVelocity] = -crate::gl!(sprite.data[sVelocity]));
        }
        crate::gl!(sprite.data[sMoveTimer] += 1);
    }
    crate::gl!(sprite.data[0] += 1);
}
pub fn UpdateJumpImpactEffect(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        FieldEffectStop(sprite, crate::gl!(sprite.data[sJumpFldEff]) as u8);
    } else {
        UpdateObjectEventSpriteInvisibility(sprite, FALSE);
        SetObjectSubpriorityByElevation(crate::gl!(sprite.data[sJumpElevation]) as u8, sprite, 0);
    }
}
pub fn WaitFieldEffectSpriteAnim(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        FieldEffectStop(sprite, crate::gl!(sprite.data[sWaitFldEff]) as u8);
    } else {
        UpdateObjectEventSpriteInvisibility(sprite, FALSE);
    }
}
fn UpdateGrassFieldEffectSubpriority(
    sprite: &crate::global::Global<Sprite>,
    elevation: u8,
    subpriority: u8,
) {
    let mut var: i16 = 0;
    let mut xhi: i16 = 0;
    let mut lyhi: i16 = 0;
    let mut yhi: i16 = 0;
    let mut ylo: i16 = 0;
    SetObjectSubpriorityByElevation(elevation, sprite, subpriority);
    for i in 0..OBJECT_EVENTS_COUNT {
        let objectEvent: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[i]);
        if crate::gl!(objectEvent.active()) != 0 {
            let graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
                (GetObjectEventGraphicsInfo(crate::gl!(objectEvent.graphicsId))).r();
            let linkedSprite: &crate::global::Global<Sprite> = {
                let gl_i31 = crate::gl!(objectEvent.spriteId);
                crate::gl!(&gSprites[gl_i31])
            };
            xhi = crate::gl!(sprite.x) + crate::gl!(sprite.centerToCornerVecX) as i16;
            var = crate::gl!(sprite.x) - crate::gl!(sprite.centerToCornerVecX) as i16;
            if xhi < crate::gl!(linkedSprite.x) && var > crate::gl!(linkedSprite.x) {
                lyhi =
                    crate::gl!(linkedSprite.y) + crate::gl!(linkedSprite.centerToCornerVecY) as i16;
                var = crate::gl!(linkedSprite.y);
                ylo = crate::gl!(sprite.y) - crate::gl!(sprite.centerToCornerVecY) as i16;
                yhi = ylo + crate::gl!(linkedSprite.centerToCornerVecY) as i16;
                if (lyhi < yhi || lyhi < ylo)
                    && var > yhi
                    && crate::gl!(sprite.subpriority) <= crate::gl!(linkedSprite.subpriority)
                {
                    crate::gl!(sprite.subpriority = crate::gl!(linkedSprite.subpriority) + 2);
                    break;
                }
            }
        }
    }
}
