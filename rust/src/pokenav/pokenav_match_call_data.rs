//! Translated from `src/pokenav_match_call_data.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_variables
)]

use crate::battle_setup::CountBattledRematchTeams;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagGet, FlagSet};
use crate::ffi::gSpecialVar_0x8004;
use crate::match_call::BufferPokedexRatingForMatchCall;
use crate::string_util::StringExpandPlaceholders;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sMrStoneTextScripts sMrStoneMatchCallHeader sNormanTextScripts sNormanMatchCallHeader sProfBirchMatchCallHeader sMomTextScripts sMomMatchCallHeader sStevenTextScripts sStevenMatchCallHeader sMayTextScripts sMayMatchCallHeader sBrendanTextScripts sBrendanMatchCallHeader sWallyTextScripts sWallyLocationData sWallyMatchCallHeader sScottTextScripts sScottMatchCallHeader sRoxanneTextScripts sRoxanneMatchCallHeader sBrawlyTextScripts sBrawlyMatchCallHeader sWattsonTextScripts sWattsonMatchCallHeader sFlanneryTextScripts sFlanneryMatchCallHeader sWinonaTextScripts sWinonaMatchCallHeader sTateLizaTextScripts sTateLizaMatchCallHeader sJuanTextScripts sJuanMatchCallHeader sSidneyTextScripts sSidneyMatchCallHeader sPhoebeTextScripts sPhoebeMatchCallHeader sGlaciaTextScripts sGlaciaMatchCallHeader sDrakeTextScripts sDrakeMatchCallHeader sWallaceTextScripts sWallaceMatchCallHeader sMatchCallHeaders sMatchCallGetEnabledFuncs sMatchCallGetMapSecFuncs sMatchCall_IsRematchableFunctions sMatchCall_HasCheckPageFunctions sMatchCall_GetRematchTableIdxFunctions sMatchCall_GetMessageFunctions sMatchCall_GetNameAndDescFunctions sCheckPageOverrides

/// `match_call_t`
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct match_call_t(crate::global::Link<u8>);

#[allow(non_snake_case)]
impl match_call_t {
    #[inline(always)]
    pub fn common(self) -> crate::global::Link<MatchCallStructCommon> {
        self.0.cast()
    }
    #[inline(always)]
    pub fn npc(self) -> crate::global::Link<MatchCallStructNPC> {
        self.0.cast()
    }
    #[inline(always)]
    pub fn trainer(self) -> crate::global::Link<MatchCallStructTrainer> {
        self.0.cast()
    }
    #[inline(always)]
    pub fn wally(self) -> crate::global::Link<MatchCallWally> {
        self.0.cast()
    }
    #[inline(always)]
    pub fn birch(self) -> crate::global::Link<MatchCallBirch> {
        self.0.cast()
    }
    #[inline(always)]
    pub fn rival(self) -> crate::global::Link<MatchCallRival> {
        self.0.cast()
    }
    #[inline(always)]
    pub fn leader(self) -> crate::global::Link<MatchCallStructTrainer> {
        self.0.cast()
    }
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for match_call_t {}

unsafe impl Sync for match_call_t {}

/// `struct MatchCallTextDataStruct`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCallTextDataStruct {
    pub text: crate::global::Link<u8>,
    pub availabilityFlag: u16,
    pub flagToSetOnCompletion: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallTextDataStruct {}

unsafe impl Sync for MatchCallTextDataStruct {}

/// `struct MatchCallCheckPageOverride`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCallCheckPageOverride {
    pub idx: u16,
    pub facilityClass: u16,
    pub flag: u32,
    pub flavorTexts: CArray<crate::global::Link<u8>, 4>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallCheckPageOverride {}

unsafe impl Sync for MatchCallCheckPageOverride {}

/// `struct MatchCallStructCommon`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct MatchCallStructCommon {
    pub r#type: u8,
    pub mapSec: u8,
    pub flag: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallStructCommon {}

unsafe impl Sync for MatchCallStructCommon {}

/// `struct MatchCallStructNPC`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCallStructNPC {
    pub r#type: u8,
    pub mapSec: u8,
    pub flag: u16,
    pub desc: crate::global::Link<u8>,
    pub name: crate::global::Link<u8>,
    pub textData: crate::global::Link<MatchCallTextDataStruct>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallStructNPC {}

unsafe impl Sync for MatchCallStructNPC {}

/// `struct MatchCallStructTrainer`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCallStructTrainer {
    pub r#type: u8,
    pub mapSec: u8,
    pub flag: u16,
    pub rematchTableIdx: u16,
    pub desc: crate::global::Link<u8>,
    pub name: crate::global::Link<u8>,
    pub textData: crate::global::Link<MatchCallTextDataStruct>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallStructTrainer {}

unsafe impl Sync for MatchCallStructTrainer {}

/// `struct MatchCallWally`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCallWally {
    pub r#type: u8,
    pub mapSec: u8,
    pub flag: u16,
    pub rematchTableIdx: u16,
    pub desc: crate::global::Link<u8>,
    pub textData: crate::global::Link<MatchCallTextDataStruct>,
    pub locationData: crate::global::Link<MatchCallLocationOverride>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallWally {}

unsafe impl Sync for MatchCallWally {}

/// `struct MatchCallBirch`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCallBirch {
    pub r#type: u8,
    pub mapSec: u8,
    pub flag: u16,
    pub desc: crate::global::Link<u8>,
    pub name: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallBirch {}

unsafe impl Sync for MatchCallBirch {}

/// `struct MatchCallRival`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchCallRival {
    pub r#type: u8,
    pub playerGender: u8,
    pub flag: u16,
    pub desc: crate::global::Link<u8>,
    pub name: crate::global::Link<u8>,
    pub textData: crate::global::Link<MatchCallTextDataStruct>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallRival {}

unsafe impl Sync for MatchCallRival {}

/// `struct MatchCallLocationOverride`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct MatchCallLocationOverride {
    pub flag: u16,
    pub mapSec: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MatchCallLocationOverride {}

unsafe impl Sync for MatchCallLocationOverride {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<match_call_t>() == 4);
    assert!(size_of::<MatchCallTextDataStruct>() == 8);
    assert!(offset_of!(MatchCallTextDataStruct, text) == 0);
    assert!(offset_of!(MatchCallTextDataStruct, availabilityFlag) == 4);
    assert!(offset_of!(MatchCallTextDataStruct, flagToSetOnCompletion) == 6);
    assert!(size_of::<MatchCallCheckPageOverride>() == 24);
    assert!(offset_of!(MatchCallCheckPageOverride, idx) == 0);
    assert!(offset_of!(MatchCallCheckPageOverride, facilityClass) == 2);
    assert!(offset_of!(MatchCallCheckPageOverride, flag) == 4);
    assert!(offset_of!(MatchCallCheckPageOverride, flavorTexts) == 8);
    assert!(size_of::<MatchCallStructCommon>() == 4);
    assert!(offset_of!(MatchCallStructCommon, r#type) == 0);
    assert!(offset_of!(MatchCallStructCommon, mapSec) == 1);
    assert!(offset_of!(MatchCallStructCommon, flag) == 2);
    assert!(size_of::<MatchCallStructNPC>() == 16);
    assert!(offset_of!(MatchCallStructNPC, r#type) == 0);
    assert!(offset_of!(MatchCallStructNPC, mapSec) == 1);
    assert!(offset_of!(MatchCallStructNPC, flag) == 2);
    assert!(offset_of!(MatchCallStructNPC, desc) == 4);
    assert!(offset_of!(MatchCallStructNPC, name) == 8);
    assert!(offset_of!(MatchCallStructNPC, textData) == 12);
    assert!(size_of::<MatchCallStructTrainer>() == 20);
    assert!(offset_of!(MatchCallStructTrainer, r#type) == 0);
    assert!(offset_of!(MatchCallStructTrainer, mapSec) == 1);
    assert!(offset_of!(MatchCallStructTrainer, flag) == 2);
    assert!(offset_of!(MatchCallStructTrainer, rematchTableIdx) == 4);
    assert!(offset_of!(MatchCallStructTrainer, desc) == 8);
    assert!(offset_of!(MatchCallStructTrainer, name) == 12);
    assert!(offset_of!(MatchCallStructTrainer, textData) == 16);
    assert!(size_of::<MatchCallWally>() == 20);
    assert!(offset_of!(MatchCallWally, r#type) == 0);
    assert!(offset_of!(MatchCallWally, mapSec) == 1);
    assert!(offset_of!(MatchCallWally, flag) == 2);
    assert!(offset_of!(MatchCallWally, rematchTableIdx) == 4);
    assert!(offset_of!(MatchCallWally, desc) == 8);
    assert!(offset_of!(MatchCallWally, textData) == 12);
    assert!(offset_of!(MatchCallWally, locationData) == 16);
    assert!(size_of::<MatchCallBirch>() == 12);
    assert!(offset_of!(MatchCallBirch, r#type) == 0);
    assert!(offset_of!(MatchCallBirch, mapSec) == 1);
    assert!(offset_of!(MatchCallBirch, flag) == 2);
    assert!(offset_of!(MatchCallBirch, desc) == 4);
    assert!(offset_of!(MatchCallBirch, name) == 8);
    assert!(size_of::<MatchCallRival>() == 16);
    assert!(offset_of!(MatchCallRival, r#type) == 0);
    assert!(offset_of!(MatchCallRival, playerGender) == 1);
    assert!(offset_of!(MatchCallRival, flag) == 2);
    assert!(offset_of!(MatchCallRival, desc) == 4);
    assert!(offset_of!(MatchCallRival, name) == 8);
    assert!(offset_of!(MatchCallRival, textData) == 12);
    assert!(size_of::<MatchCallLocationOverride>() == 4);
    assert!(offset_of!(MatchCallLocationOverride, flag) == 0);
    assert!(offset_of!(MatchCallLocationOverride, mapSec) == 2);
};

const ALWAYS_AVAILABLE: u16 = 65535;
const MC_TYPE_BIRCH: u8 = 3;
const MC_TYPE_LEADER: u8 = 5;
const MC_TYPE_RIVAL: u8 = 4;
const MC_TYPE_TRAINER: u8 = 1;
const MC_TYPE_WALLY: u8 = 2;
const NO_FLAG_TO_SET: u16 = 65535;
const REMATCH_CALL_START: u16 = 65534;

static sCheckPageOverrides: Table<CArray<MatchCallCheckPageOverride, 4>> =
    Table((&raw const crate::data::pokenav_match_call_data::sCheckPageOverrides).cast());
static sMatchCallGetEnabledFuncs: Table<CArray<Option<fn(match_call_t) -> u32>, 5>> =
    Table((&raw const crate::data::pokenav_match_call_data::sMatchCallGetEnabledFuncs).cast());
static sMatchCallGetMapSecFuncs: Table<CArray<Option<fn(match_call_t) -> u8>, 5>> =
    Table((&raw const crate::data::pokenav_match_call_data::sMatchCallGetMapSecFuncs).cast());
static sMatchCallHeaders: Table<CArray<match_call_t, 21>> =
    Table((&raw const crate::data::pokenav_match_call_data::sMatchCallHeaders).cast());
static sMatchCall_GetMessageFunctions: Table<
    CArray<Option<fn(match_call_t, crate::global::Link<u8>)>, 5>,
> = Table((&raw const crate::data::pokenav_match_call_data::sMatchCall_GetMessageFunctions).cast());
static sMatchCall_GetNameAndDescFunctions: Table<
    CArray<
        Option<
            fn(
                match_call_t,
                crate::global::Link<crate::global::Link<u8>>,
                crate::global::Link<crate::global::Link<u8>>,
            ),
        >,
        5,
    >,
> = Table(
    (&raw const crate::data::pokenav_match_call_data::sMatchCall_GetNameAndDescFunctions).cast(),
);
static sMatchCall_GetRematchTableIdxFunctions: Table<CArray<Option<fn(match_call_t) -> u32>, 5>> =
    Table(
        (&raw const crate::data::pokenav_match_call_data::sMatchCall_GetRematchTableIdxFunctions)
            .cast(),
    );
static sMatchCall_HasCheckPageFunctions: Table<CArray<Option<fn(match_call_t) -> u32>, 5>> = Table(
    (&raw const crate::data::pokenav_match_call_data::sMatchCall_HasCheckPageFunctions).cast(),
);
static sMatchCall_IsRematchableFunctions: Table<CArray<Option<fn(match_call_t) -> u32>, 5>> = Table(
    (&raw const crate::data::pokenav_match_call_data::sMatchCall_IsRematchableFunctions).cast(),
);

fn MatchCallGetFunctionIndex(matchCall: match_call_t) -> u32 {
    match {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.common()).r#type
    } {
        MC_TYPE_TRAINER | MC_TYPE_LEADER => {
            return 1;
        }
        MC_TYPE_WALLY => {
            return 2;
        }
        MC_TYPE_RIVAL => {
            return 3;
        }
        MC_TYPE_BIRCH => {
            return 4;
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
pub fn GetTrainerIdxByRematchIdx(rematchIdx: u32) -> u32 {
    (*crate::c::view::<CArray<RematchTrainer, 78>, _>(&crate::data::battle_setup::gRematchTable))
        [rematchIdx]
        .trainerIds[0] as u32
}
pub fn GetRematchIdxByTrainerIdx(trainerIdx: i32) -> i32 {
    for rematchIdx in 0..REMATCH_TABLE_ENTRIES {
        if (*crate::c::view::<CArray<RematchTrainer, 78>, _>(
            &crate::data::battle_setup::gRematchTable,
        ))[rematchIdx]
            .trainerIds[0] as i32
            == trainerIdx
        {
            return rematchIdx;
        }
    }
    -1
}
pub fn MatchCall_GetEnabled(idx: u32) -> u32 {
    if idx >= 21 {
        return FALSE as u32;
    }
    let matchCall: match_call_t = sMatchCallHeaders[idx];
    let i: u32 = MatchCallGetFunctionIndex(matchCall);
    sMatchCallGetEnabledFuncs[i].unwrap_or_else(|| crate::c::missing())(matchCall)
}
pub(crate) fn MatchCall_GetEnabled_NPC(matchCall: match_call_t) -> u32 {
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.npc()).flag
    } == 0xFFFF
    {
        return TRUE as u32;
    }
    FlagGet({
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.npc()).flag
    }) as u32
}
pub(crate) fn MatchCall_GetEnabled_Trainer(matchCall: match_call_t) -> u32 {
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.trainer()).flag
    } == 0xFFFF
    {
        return TRUE as u32;
    }
    FlagGet({
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.trainer()).flag
    }) as u32
}
pub(crate) fn MatchCall_GetEnabled_Wally(matchCall: match_call_t) -> u32 {
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.wally()).flag
    } == 0xFFFF
    {
        return TRUE as u32;
    }
    FlagGet({
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.wally()).flag
    }) as u32
}
pub(crate) fn MatchCall_GetEnabled_Rival(matchCall: match_call_t) -> u32 {
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.rival()).playerGender
    } != crate::gl!((crate::save_blocks::save2()).playerGender)
    {
        return FALSE as u32;
    }
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.rival()).flag
    } == 0xFFFF
    {
        return TRUE as u32;
    }
    FlagGet({
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.rival()).flag
    }) as u32
}
pub(crate) fn MatchCall_GetEnabled_Birch(matchCall: match_call_t) -> u32 {
    FlagGet({
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.birch()).flag
    }) as u32
}
pub fn MatchCall_GetMapSec(idx: u32) -> u8 {
    if idx >= 21 {
        return 0;
    }
    let matchCall: match_call_t = sMatchCallHeaders[idx];
    let i: u32 = MatchCallGetFunctionIndex(matchCall);
    sMatchCallGetMapSecFuncs[i].unwrap_or_else(|| crate::c::missing())(matchCall)
}
pub(crate) fn MatchCall_GetMapSec_NPC(matchCall: match_call_t) -> u8 {
    /* SAFETY: the game is the only user, as in C. */
    (*matchCall.npc()).mapSec
}
pub(crate) fn MatchCall_GetMapSec_Trainer(matchCall: match_call_t) -> u8 {
    /* SAFETY: the game is the only user, as in C. */
    (*matchCall.trainer()).mapSec
}
pub(crate) fn MatchCall_GetMapSec_Wally(matchCall: match_call_t) -> u8 {
    let mut i: i32 = 0;
    while {
        /* SAFETY: the game is the only user, as in C. */
        (*(*matchCall.wally()).locationData.at(i)).flag
    } != 0xFFFF
    {
        if FlagGet({
            /* SAFETY: the game is the only user, as in C. */
            (*(*matchCall.wally()).locationData.at(i)).flag
        }) == 0
        {
            break;
        }
        i += 1;
    }
    /* SAFETY: the game is the only user, as in C. */
    (*(*matchCall.wally()).locationData.at(i)).mapSec
}
pub(crate) fn MatchCall_GetMapSec_Rival(matchCall: match_call_t) -> u8 {
    MAPSEC_NONE as u8
}
pub(crate) fn MatchCall_GetMapSec_Birch(matchCall: match_call_t) -> u8 {
    MAPSEC_NONE as u8
}
pub fn MatchCall_IsRematchable(idx: u32) -> u32 {
    if idx >= 21 {
        return 0;
    }
    let matchCall: match_call_t = sMatchCallHeaders[idx];
    let i: u32 = MatchCallGetFunctionIndex(matchCall);
    sMatchCall_IsRematchableFunctions[i].unwrap_or_else(|| crate::c::missing())(matchCall)
}
pub(crate) fn MatchCall_IsRematchable_NPC(matchCall: match_call_t) -> u32 {
    FALSE as u32
}
pub(crate) fn MatchCall_IsRematchable_Trainer(matchCall: match_call_t) -> u32 {
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.trainer()).rematchTableIdx
    } >= REMATCH_SIDNEY as u16
    {
        return FALSE as u32;
    }
    (if crate::gl!(
        (crate::save_blocks::save1()).trainerRematches[{
            /* SAFETY: the game is the only user, as in C. */
            (*matchCall.trainer()).rematchTableIdx
        }]
    ) != 0
    {
        TRUE as i32
    } else {
        FALSE as i32
    }) as u32
}
pub(crate) fn MatchCall_IsRematchable_Wally(matchCall: match_call_t) -> u32 {
    (if crate::gl!(
        (crate::save_blocks::save1()).trainerRematches[{
            /* SAFETY: the game is the only user, as in C. */
            (*matchCall.wally()).rematchTableIdx
        }]
    ) != 0
    {
        TRUE as i32
    } else {
        FALSE as i32
    }) as u32
}
pub(crate) fn MatchCall_IsRematchable_Rival(matchCall: match_call_t) -> u32 {
    FALSE as u32
}
pub(crate) fn MatchCall_IsRematchable_Birch(matchCall: match_call_t) -> u32 {
    FALSE as u32
}
pub fn MatchCall_HasCheckPage(idx: u32) -> u32 {
    if idx >= 21 {
        return FALSE as u32;
    }
    let matchCall: match_call_t = sMatchCallHeaders[idx];
    let i: u32 = MatchCallGetFunctionIndex(matchCall);
    if sMatchCall_HasCheckPageFunctions[i].unwrap_or_else(|| crate::c::missing())(matchCall) != 0 {
        return TRUE as u32;
    }
    for i in 0..4u32 {
        if sCheckPageOverrides[i].idx as u32 == idx {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
pub(crate) fn MatchCall_HasCheckPage_NPC(matchCall: match_call_t) -> u32 {
    FALSE as u32
}
pub(crate) fn MatchCall_HasCheckPage_Trainer(matchCall: match_call_t) -> u32 {
    TRUE as u32
}
pub(crate) fn MatchCall_HasCheckPage_Wally(matchCall: match_call_t) -> u32 {
    TRUE as u32
}
pub(crate) fn MatchCall_HasCheckPage_Rival(matchCall: match_call_t) -> u32 {
    FALSE as u32
}
pub(crate) fn MatchCall_HasCheckPage_Birch(matchCall: match_call_t) -> u32 {
    FALSE as u32
}
pub fn MatchCall_GetRematchTableIdx(idx: u32) -> u32 {
    if idx >= 21 {
        return REMATCH_TABLE_ENTRIES as u32;
    }
    let matchCall: match_call_t = sMatchCallHeaders[idx];
    let i: u32 = MatchCallGetFunctionIndex(matchCall);
    sMatchCall_GetRematchTableIdxFunctions[i].unwrap_or_else(|| crate::c::missing())(matchCall)
}
pub(crate) fn MatchCall_GetRematchTableIdx_NPC(matchCall: match_call_t) -> u32 {
    REMATCH_TABLE_ENTRIES as u32
}
pub(crate) fn MatchCall_GetRematchTableIdx_Trainer(matchCall: match_call_t) -> u32 {
    ({
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.trainer()).rematchTableIdx
    }) as u32
}
pub(crate) fn MatchCall_GetRematchTableIdx_Wally(matchCall: match_call_t) -> u32 {
    ({
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.wally()).rematchTableIdx
    }) as u32
}
pub(crate) fn MatchCall_GetRematchTableIdx_Rival(matchCall: match_call_t) -> u32 {
    REMATCH_TABLE_ENTRIES as u32
}
pub(crate) fn MatchCall_GetRematchTableIdx_Birch(matchCall: match_call_t) -> u32 {
    REMATCH_TABLE_ENTRIES as u32
}
pub fn MatchCall_GetMessage(idx: u32, dest: crate::global::Link<u8>) {
    if idx >= 21 {
        return;
    }
    let matchCall: match_call_t = sMatchCallHeaders[idx];
    let i: u32 = MatchCallGetFunctionIndex(matchCall);
    sMatchCall_GetMessageFunctions[i].unwrap_or_else(|| crate::c::missing())(matchCall, dest);
}
pub(crate) fn MatchCall_GetMessage_NPC(matchCall: match_call_t, dest: crate::global::Loan<'_, u8>) {
    MatchCall_BufferCallMessageText(
        {
            /* SAFETY: the game is the only user, as in C. */
            (*matchCall.npc()).textData
        },
        dest,
    );
}
pub(crate) fn MatchCall_GetMessage_Trainer(
    matchCall: match_call_t,
    dest: crate::global::Loan<'_, u8>,
) {
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.common()).r#type
    } != MC_TYPE_LEADER
    {
        MatchCall_BufferCallMessageText(
            {
                /* SAFETY: the game is the only user, as in C. */
                (*matchCall.trainer()).textData
            },
            dest,
        );
    } else {
        MatchCall_BufferCallMessageTextByRematchTeam(
            {
                /* SAFETY: the game is the only user, as in C. */
                (*matchCall.leader()).textData
            },
            {
                /* SAFETY: the game is the only user, as in C. */
                (*matchCall.leader()).rematchTableIdx
            },
            dest,
        );
    }
}
pub(crate) fn MatchCall_GetMessage_Wally(
    matchCall: match_call_t,
    dest: crate::global::Loan<'_, u8>,
) {
    MatchCall_BufferCallMessageText(
        {
            /* SAFETY: the game is the only user, as in C. */
            (*matchCall.wally()).textData
        },
        dest,
    );
}
pub(crate) fn MatchCall_GetMessage_Rival(
    matchCall: match_call_t,
    dest: crate::global::Loan<'_, u8>,
) {
    MatchCall_BufferCallMessageText(
        {
            /* SAFETY: the game is the only user, as in C. */
            (*matchCall.rival()).textData
        },
        dest,
    );
}
pub(crate) fn MatchCall_GetMessage_Birch(
    matchCall: match_call_t,
    dest: crate::global::Loan<'_, u8>,
) {
    BufferPokedexRatingForMatchCall(dest);
}
fn MatchCall_BufferCallMessageText(
    textData: crate::global::Loan<'_, MatchCallTextDataStruct>,
    dest: crate::global::Loan<'_, u8>,
) {
    let mut i: u32 = 0;
    while !(*textData.at(i)).text.is_null() {
        i += 1;
    }
    i = i.saturating_sub(1);
    while i != 0 {
        if (*textData.at(i)).availabilityFlag != ALWAYS_AVAILABLE
            && FlagGet((*textData.at(i)).availabilityFlag) == TRUE
        {
            break;
        }
        i -= 1;
    }
    if (*textData.at(i)).flagToSetOnCompletion != NO_FLAG_TO_SET {
        FlagSet((*textData.at(i)).flagToSetOnCompletion);
    }
    StringExpandPlaceholders(dest, ((*textData.at(i)).text).rom());
}
fn MatchCall_BufferCallMessageTextByRematchTeam(
    textData: crate::global::Loan<'_, MatchCallTextDataStruct>,
    idx: u16,
    dest: crate::global::Loan<'_, u8>,
) {
    let mut i: u32 = 0;
    while !(*textData.at(i)).text.is_null() {
        if (*textData.at(i)).availabilityFlag == REMATCH_CALL_START {
            break;
        }
        if (*textData.at(i)).availabilityFlag != ALWAYS_AVAILABLE
            && FlagGet((*textData.at(i)).availabilityFlag) == 0
        {
            break;
        }
        i += 1;
    }
    if (*textData.at(i)).availabilityFlag != REMATCH_CALL_START {
        i = i.saturating_sub(1);
        if (*textData.at(i)).flagToSetOnCompletion != NO_FLAG_TO_SET {
            FlagSet((*textData.at(i)).flagToSetOnCompletion);
        }
        StringExpandPlaceholders(dest, ((*textData.at(i)).text).rom());
    } else {
        if FlagGet(FLAG_SYS_GAME_CLEAR) != 0 {
            if crate::gl!((crate::save_blocks::save1()).trainerRematches[idx]) != 0 {
                i += 2;
            } else if CountBattledRematchTeams(idx) >= 2 {
                i += 3;
            } else {
                i += 1;
            }
        }
        StringExpandPlaceholders(dest, ((*textData.at(i)).text).rom());
    }
}
pub fn MatchCall_GetNameAndDesc(
    idx: u32,
    desc: crate::global::Link<crate::global::Link<u8>>,
    name: crate::global::Link<crate::global::Link<u8>>,
) {
    if idx >= 21 {
        return;
    }
    let matchCall: match_call_t = sMatchCallHeaders[idx];
    let i: u32 = MatchCallGetFunctionIndex(matchCall);
    sMatchCall_GetNameAndDescFunctions[i].unwrap_or_else(|| crate::c::missing())(
        matchCall, desc, name,
    );
}
pub(crate) fn MatchCall_GetNameAndDesc_NPC(
    matchCall: match_call_t,
    mut desc: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut name: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    *desc = {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.npc()).desc
    };
    *name = {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.npc()).name
    };
}
pub(crate) fn MatchCall_GetNameAndDesc_Trainer(
    matchCall: match_call_t,
    mut desc: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut name: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    let mut _matchCall: match_call_t = matchCall;
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*_matchCall.trainer()).name.is_null()
    } {
        MatchCall_GetNameAndDescByRematchIdx(
            {
                /* SAFETY: the game is the only user, as in C. */
                (*_matchCall.trainer()).rematchTableIdx
            } as u32,
            desc,
            name,
        );
    } else {
        *name = {
            /* SAFETY: the game is the only user, as in C. */
            (*_matchCall.trainer()).name
        };
    }
    *desc = {
        /* SAFETY: the game is the only user, as in C. */
        (*_matchCall.trainer()).desc
    };
}
pub(crate) fn MatchCall_GetNameAndDesc_Wally(
    matchCall: match_call_t,
    mut desc: crate::global::Loan<'_, crate::global::Link<u8>>,
    name: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    MatchCall_GetNameAndDescByRematchIdx(
        {
            /* SAFETY: the game is the only user, as in C. */
            (*matchCall.wally()).rematchTableIdx
        } as u32,
        desc,
        name,
    );
    *desc = {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.wally()).desc
    };
}
pub(crate) fn MatchCall_GetNameAndDesc_Rival(
    matchCall: match_call_t,
    mut desc: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut name: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    *desc = {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.rival()).desc
    };
    *name = {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.rival()).name
    };
}
pub(crate) fn MatchCall_GetNameAndDesc_Birch(
    matchCall: match_call_t,
    mut desc: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut name: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    *desc = {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.birch()).desc
    };
    *name = {
        /* SAFETY: the game is the only user, as in C. */
        (*matchCall.birch()).name
    };
}
fn MatchCall_GetNameAndDescByRematchIdx(
    idx: u32,
    mut desc: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut name: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    let trainer: &crate::global::Global<Trainer> = crate::global::cell(
        (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
            .as_ptr()
            .cast_mut()
            .at(GetTrainerIdxByRematchIdx(idx)),
    );
    *desc = crate::global::Link::first(
        &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
            &crate::data::data_tables::gTrainerClassNames,
        ))[crate::gl!(trainer.trainerClass)],
    );
    *name = crate::global::Loan::to(crate::gl!(&trainer.trainerName[0]));
}
pub fn MatchCall_GetOverrideFlavorText(idx: u32, offset: u32) -> crate::global::Link<u8> {
    let mut i: u32 = 0;
    while i < 4 {
        if sCheckPageOverrides[i].idx as u32 == idx {
            while i + 1 < 4
                && sCheckPageOverrides[i + 1].idx as u32 == idx
                && FlagGet(sCheckPageOverrides[i + 1].flag as u16) != 0
            {
                i += 1;
            }
            return sCheckPageOverrides[i].flavorTexts[offset];
        }
        i += 1;
    }
    crate::global::Link::NULL
}
pub fn MatchCall_GetOverrideFacilityClass(idx: u32) -> i32 {
    for i in 0..4u32 {
        if sCheckPageOverrides[i].idx as u32 == idx {
            return sCheckPageOverrides[i].facilityClass as i32;
        }
    }
    -1
}
pub fn MatchCall_HasRematchId(idx: u32) -> u32 {
    for i in 0..21i32 {
        let id: u32 = MatchCall_GetRematchTableIdx(i as u32);
        if id != REMATCH_TABLE_ENTRIES as u32 && id == idx {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
#[unsafe(no_mangle)]
pub fn SetMatchCallRegisteredFlag() {
    let index: i32 = GetRematchIdxByTrainerIdx(gSpecialVar_0x8004.get() as i32);
    if index >= 0 {
        FlagSet(TRAINER_REGISTERED_FLAGS_START + index as u16);
    }
}
