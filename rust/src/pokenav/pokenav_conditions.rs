//! Translated from `src/pokenav_conditions.c` by tools/rustport/c2rs.py.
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
    clippy::int_plus_one,
    dead_code,
    unused_assignments
)]

use crate::agb_main::gKeyRepeatStartDelay;
use crate::agb_main::gMain;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::menu_specialized::{
    ConditionGraph_CalcPositions, ConditionGraph_Init, ConditionGraph_SetNewPositions,
    GetBoxOrPartyMonData,
};
use crate::mon_markings::HandleMonMarkingsMenuInput;
use crate::pokemon::{
    CalculatePlayerPartyCount, GetBoxMonGender, GetLevelFromBoxMonExp, GetMonData2, GetMonGender,
    GetMonSpritePalFromSpeciesAndPersonality, SetMonData, gPlayerParty,
};
use crate::pokemon_storage_system::{GetBoxNamePtr, GetBoxedMonPtr, SetBoxMonDataAt};
use crate::pokenav::{AllocSubstruct, FreePokenavSubstruct};
use crate::pokenav_conditions_gfx::GetMonMarkingsData;
use crate::sound::PlaySE;
use crate::string_util::StringGet_Nickname;
use crate::string_util::{ConvertIntToDecimalStringN, StringCompare, StringCopyPadded};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `LoadSpecialPokePic` with this module's view of its types.
#[inline]
fn LoadSpecialPokePic(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
    a4: u8,
) {
    crate::decompress::LoadSpecialPokePic(crate::global::View::of_cell(a0).cast(), a1, a2, a3, a4);
}

/// `struct Pokenav_ConditionMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pokenav_ConditionMenu {
    pub monPal: CArray<CArray<u32, 32>, 3>,
    pub fill: CArray<u8, 384>,
    pub monPicGfx: CArray<CArray<u32, 2048>, 3>,
    pub inSearchMode: u8,
    pub toLoadListIndex: i16,
    pub callback: Option<fn(crate::global::Ref<Pokenav_ConditionMenu>) -> u32>,
    pub fill2: CArray<u8, 24>,
    pub locationText: CArray<CArray<u8, 24>, 3>,
    pub nameText: CArray<CArray<u8, 64>, 3>,
    pub graph: ConditionGraph,
    pub numSparkles: CArray<u8, 3>,
    pub monMarks: CArray<u8, 3>,
    pub loadId: i8,
    pub nextLoadIdDown: i8,
    pub nextLoadIdUp: i8,
    pub toLoadId: i8,
    pub state: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Pokenav_ConditionMenu {}

unsafe impl Sync for Pokenav_ConditionMenu {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Pokenav_ConditionMenu>() == 26508);
    assert!(offset_of!(Pokenav_ConditionMenu, monPal) == 0);
    assert!(offset_of!(Pokenav_ConditionMenu, fill) == 384);
    assert!(offset_of!(Pokenav_ConditionMenu, monPicGfx) == 768);
    assert!(offset_of!(Pokenav_ConditionMenu, inSearchMode) == 25344);
    assert!(offset_of!(Pokenav_ConditionMenu, toLoadListIndex) == 25346);
    assert!(offset_of!(Pokenav_ConditionMenu, callback) == 25348);
    assert!(offset_of!(Pokenav_ConditionMenu, fill2) == 25352);
    assert!(offset_of!(Pokenav_ConditionMenu, locationText) == 25376);
    assert!(offset_of!(Pokenav_ConditionMenu, nameText) == 25448);
    assert!(offset_of!(Pokenav_ConditionMenu, graph) == 25640);
    assert!(offset_of!(Pokenav_ConditionMenu, numSparkles) == 26496);
    assert!(offset_of!(Pokenav_ConditionMenu, monMarks) == 26499);
    assert!(offset_of!(Pokenav_ConditionMenu, loadId) == 26502);
    assert!(offset_of!(Pokenav_ConditionMenu, nextLoadIdDown) == 26503);
    assert!(offset_of!(Pokenav_ConditionMenu, nextLoadIdUp) == 26504);
    assert!(offset_of!(Pokenav_ConditionMenu, toLoadId) == 26505);
    assert!(offset_of!(Pokenav_ConditionMenu, state) == 26506);
};

/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

pub fn PokenavCallback_Init_ConditionGraph_Party() -> u32 {
    let mut menu: crate::global::Loan<'_, Pokenav_ConditionMenu> =
        AllocSubstruct(POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU, 26508).cast();
    if menu.is_null() {
        return FALSE as u32;
    }
    ConditionGraph_Init(crate::gl!(&(menu.r()).graph));
    InitPartyConditionListParameters();
    gKeyRepeatStartDelay.set(20);
    (*menu).callback = Some(HandleConditionMenuInput);
    TRUE as u32
}
pub fn PokenavCallback_Init_ConditionGraph_Search() -> u32 {
    let mut menu: crate::global::Loan<'_, Pokenav_ConditionMenu> =
        AllocSubstruct(POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU, 26508).cast();
    if menu.is_null() {
        return FALSE as u32;
    }
    ConditionGraph_Init(crate::gl!(&(menu.r()).graph));
    InitSearchResultsConditionList();
    gKeyRepeatStartDelay.set(20);
    (*menu).callback = Some(HandleConditionMenuInput);
    TRUE as u32
}
pub fn GetConditionGraphMenuCallback() -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::gl!(menu.callback).unwrap_or_else(|| crate::c::missing())(menu)
}
pub(crate) fn HandleConditionMenuInput(menu: &crate::global::Global<Pokenav_ConditionMenu>) -> u32 {
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    let mut ret: u32 = ConditionGraphHandleDpadInput(menu) as u32;
    if ret == CONDITION_FUNC_NONE {
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            PlaySE(SE_SELECT);
            crate::gl!(menu.callback = Some(GetConditionReturnCallback));
            ret = CONDITION_FUNC_RETURN;
        } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            if crate::gl!(menu.inSearchMode) == 0 {
                if crate::gl!(monListPtr.currIndex) as i32
                    == crate::gl!(monListPtr.listCount) as i32 - 1
                {
                    PlaySE(SE_SELECT);
                    crate::gl!(menu.callback = Some(GetConditionReturnCallback));
                    ret = CONDITION_FUNC_RETURN;
                }
            } else {
                PlaySE(SE_SELECT);
                ret = CONDITION_FUNC_ADD_MARKINGS;
                crate::gl!(menu.callback = Some(OpenMarkingsMenu));
            }
        }
    }
    ret
}
pub(crate) fn OpenMarkingsMenu(menu: &crate::global::Global<Pokenav_ConditionMenu>) -> u32 {
    let mut monListPtr: &crate::global::Global<PokenavMonList> = crate::global::nothing();
    let mut markings: u8 = 0;
    let mut ret: u32 = CONDITION_FUNC_NONE;
    let mut boxId: u32 = 0;
    let mut monId: u32 = 0;
    if HandleMonMarkingsMenuInput() == 0 {
        crate::gl!(menu.monMarks[crate::gl!(menu.loadId)] = GetMonMarkingsData());
        monListPtr =
            crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
        boxId = crate::gl!(monListPtr.monData[crate::gl!(monListPtr.currIndex)].boxId) as u32;
        monId = crate::gl!(monListPtr.monData[crate::gl!(monListPtr.currIndex)].monId) as u32;
        markings = crate::gl!(menu.monMarks[crate::gl!(menu.loadId)]);
        if boxId == TOTAL_BOXES_COUNT as u32 {
            SetMonData(
                crate::gl!(&gPlayerParty[monId]),
                MON_DATA_MARKINGS,
                crate::global::Loan::of(&mut markings).cast(),
            );
        } else {
            SetBoxMonDataAt(
                boxId as u8,
                monId as u8,
                MON_DATA_MARKINGS,
                crate::global::Loan::of(&mut markings).cast(),
            );
        }
        crate::gl!(menu.callback = Some(HandleConditionMenuInput));
        ret = CONDITION_FUNC_CLOSE_MARKINGS;
    }
    ret
}
pub(crate) fn GetConditionReturnCallback(
    menu: &crate::global::Global<Pokenav_ConditionMenu>,
) -> u32 {
    if crate::gl!(menu.inSearchMode) == 0 {
        return POKENAV_CONDITION_MENU;
    } else {
        return POKENAV_RETURN_CONDITION_SEARCH;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn FreeConditionGraphMenuSubstruct1() {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    if crate::gl!(menu.inSearchMode) == 0 {
        FreePokenavSubstruct(POKENAV_SUBSTRUCT_MON_LIST);
    }
    FreePokenavSubstruct(POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU);
}
fn ConditionGraphHandleDpadInput(menu: &crate::global::Global<Pokenav_ConditionMenu>) -> u8 {
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    let mut ret: u8 = CONDITION_FUNC_NONE as u8;
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_UP != 0 {
        if crate::gl!(menu.inSearchMode) == 0 || crate::gl!(monListPtr.currIndex) != 0 {
            PlaySE(SE_SELECT);
            ret = SwitchConditionSummaryIndex(TRUE);
        }
    } else if crate::gl!(gMain.heldKeys) as i32 & DPAD_DOWN != 0
        && (crate::gl!(menu.inSearchMode) == 0
            || (crate::gl!(monListPtr.currIndex) as i32)
                < crate::gl!(monListPtr.listCount) as i32 - 1)
    {
        PlaySE(SE_SELECT);
        ret = SwitchConditionSummaryIndex(FALSE);
    }
    ret
}
fn SwitchConditionSummaryIndex(moveUp: u8) -> u8 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    let newLoadId: u16 = (if moveUp != 0 {
        crate::gl!(menu.nextLoadIdUp)
    } else {
        crate::gl!(menu.nextLoadIdDown)
    }) as u16;
    ConditionGraph_SetNewPositions(
        crate::gl!(&menu.graph),
        crate::global::Loan::to(crate::gl!(
            &menu.graph.savedPositions[crate::gl!(menu.loadId)][0]
        )),
        crate::global::Loan::to(crate::gl!(&menu.graph.savedPositions[newLoadId][0])),
    );
    let wasNotLastMon: u8 = (crate::gl!(monListPtr.currIndex) as i32
        != (if IsConditionMenuSearchMode() != 0 {
            crate::gl!(monListPtr.listCount) as i32
        } else {
            crate::gl!(monListPtr.listCount) as i32 - 1
        })) as u8;
    if moveUp != 0 {
        crate::gl!(menu.nextLoadIdUp = crate::gl!(menu.nextLoadIdDown));
        crate::gl!(menu.nextLoadIdDown = crate::gl!(menu.loadId));
        crate::gl!(menu.loadId = newLoadId as i8);
        crate::gl!(menu.toLoadId = crate::gl!(menu.nextLoadIdUp));
        crate::gl!(
            monListPtr.currIndex = (if crate::gl!(monListPtr.currIndex) == 0 {
                crate::gl!(monListPtr.listCount) as i32 - 1
            } else {
                crate::gl!(monListPtr.currIndex) as i32 - 1
            }) as u16
        );
        crate::gl!(
            menu.toLoadListIndex = (if crate::gl!(monListPtr.currIndex) != 0 {
                crate::gl!(monListPtr.currIndex) as i32 - 1
            } else {
                crate::gl!(monListPtr.listCount) as i32 - 1
            }) as i16
        );
    } else {
        crate::gl!(menu.nextLoadIdDown = crate::gl!(menu.nextLoadIdUp));
        crate::gl!(menu.nextLoadIdUp = crate::gl!(menu.loadId));
        crate::gl!(menu.loadId = newLoadId as i8);
        crate::gl!(menu.toLoadId = crate::gl!(menu.nextLoadIdDown));
        crate::gl!(
            monListPtr.currIndex = (if (crate::gl!(monListPtr.currIndex) as i32)
                < crate::gl!(monListPtr.listCount) as i32 - 1
            {
                crate::gl!(monListPtr.currIndex) as i32 + 1
            } else {
                0
            }) as u16
        );
        crate::gl!(
            menu.toLoadListIndex = (if (crate::gl!(monListPtr.currIndex) as i32)
                < crate::gl!(monListPtr.listCount) as i32 - 1
            {
                crate::gl!(monListPtr.currIndex) as i32 + 1
            } else {
                0
            }) as i16
        );
    }
    let isNotLastMon: u8 = (crate::gl!(monListPtr.currIndex) as i32
        != (if IsConditionMenuSearchMode() != 0 {
            crate::gl!(monListPtr.listCount) as i32
        } else {
            crate::gl!(monListPtr.listCount) as i32 - 1
        })) as u8;
    if wasNotLastMon == 0 {
        return CONDITION_FUNC_NO_TRANSITION;
    } else if isNotLastMon == 0 {
        return CONDITION_FUNC_SLIDE_MON_OUT;
    } else {
        return CONDITION_FUNC_SLIDE_MON_IN;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn LoadConditionGraphMenuGfx() -> u32 {
    let mut var: i32 = 0;
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    match crate::gl!(menu.state) {
        0 => {
            CopyMonNameGenderLocation(crate::gl!(monListPtr.currIndex) as i16, 0);
        }
        1 => {
            GetMonConditionGraphData(crate::gl!(monListPtr.currIndex) as i16, 0);
        }
        2 => {
            ConditionGraphDrawMonPic(crate::gl!(monListPtr.currIndex) as i16, 0);
        }
        3 => {
            if crate::gl!(monListPtr.listCount) == 1 {
                crate::gl!(menu.loadId = 0);
                crate::gl!(menu.nextLoadIdDown = 0);
                crate::gl!(menu.nextLoadIdUp = 0);
                crate::gl!(menu.state = 0);
                return TRUE as u32;
            } else {
                crate::gl!(menu.loadId = 0);
                crate::gl!(menu.nextLoadIdDown = 1);
                crate::gl!(menu.nextLoadIdUp = 2);
            }
        }
        4 => {
            var = crate::gl!(monListPtr.currIndex) as i32 + 1;
            if var >= crate::gl!(monListPtr.listCount) as i32 {
                var = 0;
            }
            CopyMonNameGenderLocation(var as i16, 1);
        }
        5 => {
            var = crate::gl!(monListPtr.currIndex) as i32 + 1;
            if var >= crate::gl!(monListPtr.listCount) as i32 {
                var = 0;
            }
            GetMonConditionGraphData(var as i16, 1);
        }
        6 => {
            var = crate::gl!(monListPtr.currIndex) as i32 + 1;
            if var >= crate::gl!(monListPtr.listCount) as i32 {
                var = 0;
            }
            ConditionGraphDrawMonPic(var as i16, 1);
        }
        7 => {
            CopyMonNameGenderLocation(
                (if crate::gl!(monListPtr.currIndex) as i32 - 1 >= 0 {
                    crate::gl!(monListPtr.currIndex) as i32 - 1
                } else {
                    crate::gl!(monListPtr.listCount) as i32 - 1
                }) as i16,
                2,
            );
        }
        8 => {
            GetMonConditionGraphData(
                (if crate::gl!(monListPtr.currIndex) as i32 - 1 >= 0 {
                    crate::gl!(monListPtr.currIndex) as i32 - 1
                } else {
                    crate::gl!(monListPtr.listCount) as i32 - 1
                }) as i16,
                2,
            );
        }
        9 => {
            ConditionGraphDrawMonPic(
                (if crate::gl!(monListPtr.currIndex) as i32 - 1 >= 0 {
                    crate::gl!(monListPtr.currIndex) as i32 - 1
                } else {
                    crate::gl!(monListPtr.listCount) as i32 - 1
                }) as i16,
                2,
            );
            crate::gl!(menu.state = 0);
            return TRUE as u32;
        }
        _ => {}
    }
    crate::gl!(menu.state += 1);
    FALSE as u32
}
pub fn LoadNextConditionMenuMonData(mode: u8) -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    match mode {
        CONDITION_LOAD_MON_INFO => {
            CopyMonNameGenderLocation(
                crate::gl!(menu.toLoadListIndex),
                crate::gl!(menu.toLoadId) as u8,
            );
        }
        CONDITION_LOAD_GRAPH => {
            GetMonConditionGraphData(
                crate::gl!(menu.toLoadListIndex),
                crate::gl!(menu.toLoadId) as u8,
            );
        }
        CONDITION_LOAD_MON_PIC => {
            ConditionGraphDrawMonPic(
                crate::gl!(menu.toLoadListIndex),
                crate::gl!(menu.toLoadId) as u8,
            );
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
pub fn CopyStringLeftAlignedToConditionData<'a>(
    mut dst: crate::global::Link<u8>,
    mut src: crate::global::Loan<'a, u8>,
    mut n: i16,
) -> crate::global::Loan<'a, u8> {
    while *src != EOS {
        *({
            let t1 = dst;
            dst = dst.at(1);
            t1
        }) = *({
            let t3 = src;
            src = src.at(1);
            t3
        });
        n -= 1;
    }
    while ({
        let t4 = n;
        n -= 1;
        t4
    }) > 0
    {
        *({
            let t5 = dst;
            dst = dst.at(1);
            t5
        }) = CHAR_SPACE;
    }
    *dst = EOS;
    dst
}
fn CopyConditionMonNameGender<'a>(
    mut str: crate::global::Loan<'a, u8>,
    listId: u16,
    skipPadding: u8,
) -> crate::global::Loan<'a, u8> {
    let mut boxId: u16 = 0;
    let mut monId: u16 = 0;
    let mut gender: u16 = 0;
    let mut level: u16 = 0;
    let mut boxMon: &crate::global::Global<BoxPokemon> = crate::global::nothing();
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    boxId = crate::gl!(monListPtr.monData[listId].boxId) as u16;
    monId = crate::gl!(monListPtr.monData[listId].monId) as u16;
    *({
        let t1 = str;
        str = str.at(1);
        t1
    }) = EXT_CTRL_CODE_BEGIN;
    *({
        let t2 = str;
        str = str.at(1);
        t2
    }) = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW;
    *({
        let t3 = str;
        str = str.at(1);
        t3
    }) = TEXT_COLOR_BLUE;
    *({
        let t4 = str;
        str = str.at(1);
        t4
    }) = TEXT_COLOR_TRANSPARENT;
    *({
        let t5 = str;
        str = str.at(1);
        t5
    }) = TEXT_COLOR_LIGHT_BLUE;
    if GetBoxOrPartyMonData(boxId, monId, MON_DATA_IS_EGG, crate::global::Link::NULL) != 0 {
        return StringCopyPadded(
            str,
            crate::global::Rom::table(&crate::data::strings::gText_EggNickname),
            CHAR_SPACE,
            12,
        );
    }
    GetBoxOrPartyMonData(boxId, monId, MON_DATA_NICKNAME, str);
    StringGet_Nickname(str);
    let species: u16 =
        GetBoxOrPartyMonData(boxId, monId, MON_DATA_SPECIES, crate::global::Link::NULL) as u16;
    if boxId == TOTAL_BOXES_COUNT as u16 {
        level = GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_LEVEL) as u16;
        gender = GetMonGender(crate::gl!(&gPlayerParty[monId])) as u16;
    } else {
        boxMon = (GetBoxedMonPtr(boxId as u8, monId as u8)).r();
        gender = GetBoxMonGender(boxMon) as u16;
        level = GetLevelFromBoxMonExp(boxMon) as u16;
    }
    if (species == SPECIES_NIDORAN_F || species == SPECIES_NIDORAN_M)
        && StringCompare(
            str.rom(),
            crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[species],
            ),
        ) == 0
    {
        gender = MON_GENDERLESS as u16;
    }
    let mut str_: crate::global::Loan<'_, u8> = str;
    while *str_ != EOS {
        str_ = str_.at(1);
    }
    *({
        let t6 = str_;
        str_ = str_.at(1);
        t6
    }) = EXT_CTRL_CODE_BEGIN;
    *({
        let t7 = str_;
        str_ = str_.at(1);
        t7
    }) = EXT_CTRL_CODE_SKIP_TO;
    *({
        let t8 = str_;
        str_ = str_.at(1);
        t8
    }) = 60;
    match gender {
        0 => {
            *({
                let t10 = str_;
                str_ = str_.at(1);
                t10
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t11 = str_;
                str_ = str_.at(1);
                t11
            }) = EXT_CTRL_CODE_COLOR;
            *({
                let t12 = str_;
                str_ = str_.at(1);
                t12
            }) = TEXT_COLOR_RED;
            *({
                let t13 = str_;
                str_ = str_.at(1);
                t13
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t14 = str_;
                str_ = str_.at(1);
                t14
            }) = EXT_CTRL_CODE_SHADOW;
            *({
                let t15 = str_;
                str_ = str_.at(1);
                t15
            }) = TEXT_COLOR_LIGHT_RED;
            *({
                let t16 = str_;
                str_ = str_.at(1);
                t16
            }) = CHAR_MALE;
        }
        254 => {
            *({
                let t17 = str_;
                str_ = str_.at(1);
                t17
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t18 = str_;
                str_ = str_.at(1);
                t18
            }) = EXT_CTRL_CODE_COLOR;
            *({
                let t19 = str_;
                str_ = str_.at(1);
                t19
            }) = TEXT_COLOR_GREEN;
            *({
                let t20 = str_;
                str_ = str_.at(1);
                t20
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t21 = str_;
                str_ = str_.at(1);
                t21
            }) = EXT_CTRL_CODE_SHADOW;
            *({
                let t22 = str_;
                str_ = str_.at(1);
                t22
            }) = TEXT_COLOR_LIGHT_GREEN;
            *({
                let t23 = str_;
                str_ = str_.at(1);
                t23
            }) = CHAR_FEMALE;
        }
        _ => {
            *({
                let t9 = str_;
                str_ = str_.at(1);
                t9
            }) = CHAR_SPACER;
        }
    }
    *({
        let t24 = str_;
        str_ = str_.at(1);
        t24
    }) = EXT_CTRL_CODE_BEGIN;
    *({
        let t25 = str_;
        str_ = str_.at(1);
        t25
    }) = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW;
    *({
        let t26 = str_;
        str_ = str_.at(1);
        t26
    }) = TEXT_COLOR_BLUE;
    *({
        let t27 = str_;
        str_ = str_.at(1);
        t27
    }) = TEXT_COLOR_TRANSPARENT;
    *({
        let t28 = str_;
        str_ = str_.at(1);
        t28
    }) = TEXT_COLOR_LIGHT_BLUE;
    *({
        let t29 = str_;
        str_ = str_.at(1);
        t29
    }) = CHAR_SLASH;
    *({
        let t30 = str_;
        str_ = str_.at(1);
        t30
    }) = CHAR_EXTRA_SYMBOL;
    *({
        let t31 = str_;
        str_ = str_.at(1);
        t31
    }) = CHAR_LV_2;
    let txtPtr: crate::global::Loan<'_, u8> = str_;
    str_ = ConvertIntToDecimalStringN(str_, level as i32, STR_CONV_MODE_LEFT_ALIGN, 3);
    let mut lvlDigits: u16 =
        (str_.ptr() as usize).wrapping_sub(txtPtr.ptr() as usize) as i32 as u16;
    *({
        let t32 = str_;
        str_ = str_.at(1);
        t32
    }) = CHAR_SPACE;
    if skipPadding == 0 {
        lvlDigits = 3 - lvlDigits;
        while ({
            let t33 = lvlDigits;
            lvlDigits -= 1;
            t33
        }) != 0
        {
            *({
                let t34 = str_;
                str_ = str_.at(1);
                t34
            }) = CHAR_SPACE;
        }
    }
    *str_ = EOS;
    str_
}
fn CopyMonNameGenderLocation(listId: i16, loadId: u8) {
    let mut boxId: u16 = 0;
    let mut i: u16 = 0;
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    if listId as i32
        != (if IsConditionMenuSearchMode() != 0 {
            crate::gl!(monListPtr.listCount) as i32
        } else {
            crate::gl!(monListPtr.listCount) as i32 - 1
        })
    {
        CopyConditionMonNameGender(
            crate::global::Loan::to(crate::gl!(&menu.nameText[loadId][0])),
            listId as u16,
            FALSE,
        );
        boxId = crate::gl!(monListPtr.monData[listId].boxId) as u16;
        crate::gl!(menu.locationText[loadId][0] = EXT_CTRL_CODE_BEGIN);
        crate::gl!(menu.locationText[loadId][1] = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW);
        crate::gl!(menu.locationText[loadId][2] = TEXT_COLOR_BLUE);
        crate::gl!(menu.locationText[loadId][3] = TEXT_COLOR_TRANSPARENT);
        crate::gl!(menu.locationText[loadId][4] = TEXT_COLOR_LIGHT_BLUE);
        if boxId == TOTAL_BOXES_COUNT as u16 {
            CopyStringLeftAlignedToConditionData(
                crate::global::Loan::to(crate::gl!(&menu.locationText[loadId][5])),
                crate::global::Link::table(&crate::data::strings::gText_InParty),
                BOX_NAME_LENGTH,
            );
        } else {
            CopyStringLeftAlignedToConditionData(
                crate::global::Loan::to(crate::gl!(&menu.locationText[loadId][5])),
                GetBoxNamePtr(boxId as u8),
                BOX_NAME_LENGTH,
            );
        }
    } else {
        i = 0;
        while i < 12 {
            crate::gl!(menu.nameText[loadId][i] = CHAR_SPACE);
            i += 1;
        }
        crate::gl!(menu.nameText[loadId][i] = EOS);
        i = 0;
        while i < BOX_NAME_LENGTH as u16 {
            crate::gl!(menu.locationText[loadId][i] = CHAR_SPACE);
            i += 1;
        }
        crate::gl!(menu.locationText[loadId][i] = EOS);
    }
}
fn InitPartyConditionListParameters() {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    let monListPtr: &crate::global::Global<PokenavMonList> =
        AllocSubstruct(POKENAV_SUBSTRUCT_MON_LIST, 1708).seen();
    crate::gl!(menu.inSearchMode = FALSE);
    let mut i: u16 = 0;
    let mut count: u16 = 0;
    while i < CalculatePlayerPartyCount() as u16 {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0 {
            crate::gl!(monListPtr.monData[count].boxId = TOTAL_BOXES_COUNT);
            crate::gl!(monListPtr.monData[count].monId = i as u8);
            crate::gl!(monListPtr.monData[count].data = 0);
            count += 1;
        }
        i += 1;
    }
    crate::gl!(monListPtr.monData[count].boxId = 0);
    crate::gl!(monListPtr.monData[count].monId = 0);
    crate::gl!(monListPtr.monData[count].data = 0);
    crate::gl!(monListPtr.currIndex = 0);
    crate::gl!(monListPtr.listCount = count + 1);
    crate::gl!(menu.state = 0);
}
fn InitSearchResultsConditionList() {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::gl!(menu.inSearchMode = TRUE);
    crate::gl!(menu.state = 0);
}
fn GetMonConditionGraphData(listId: i16, loadId: u8) {
    let mut boxId: u16 = 0;
    let mut monId: u16 = 0;
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    if listId as i32
        != (if IsConditionMenuSearchMode() != 0 {
            crate::gl!(monListPtr.listCount) as i32
        } else {
            crate::gl!(monListPtr.listCount) as i32 - 1
        })
    {
        boxId = crate::gl!(monListPtr.monData[listId].boxId) as u16;
        monId = crate::gl!(monListPtr.monData[listId].monId) as u16;
        crate::gl!(
            menu.graph.conditions[loadId][0] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_COOL, crate::global::Link::NULL) as u8
        );
        crate::gl!(
            menu.graph.conditions[loadId][1] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_TOUGH, crate::global::Link::NULL) as u8
        );
        crate::gl!(
            menu.graph.conditions[loadId][2] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_SMART, crate::global::Link::NULL) as u8
        );
        crate::gl!(
            menu.graph.conditions[loadId][3] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_CUTE, crate::global::Link::NULL) as u8
        );
        crate::gl!(
            menu.graph.conditions[loadId][4] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_BEAUTY, crate::global::Link::NULL)
                    as u8
        );
        crate::gl!(
            menu.numSparkles[loadId] =
                (if GetBoxOrPartyMonData(boxId, monId, MON_DATA_SHEEN, crate::global::Link::NULL)
                    != 255
                {
                    GetBoxOrPartyMonData(boxId, monId, MON_DATA_SHEEN, crate::global::Link::NULL)
                        / 29
                } else {
                    9
                }) as u8
        );
        crate::gl!(
            menu.monMarks[loadId] =
                GetBoxOrPartyMonData(boxId, monId, MON_DATA_MARKINGS, crate::global::Link::NULL)
                    as u8
        );
        ConditionGraph_CalcPositions(
            crate::global::Loan::to(crate::gl!(&menu.graph.conditions[loadId][0])),
            crate::global::Loan::to(crate::gl!(&menu.graph.savedPositions[loadId][0])),
        );
    } else {
        for i in 0..CONDITION_COUNT {
            crate::gl!(menu.graph.conditions[loadId][i] = 0);
            crate::gl!(menu.graph.savedPositions[loadId][i].x = CONDITION_GRAPH_CENTER_X);
            crate::gl!(menu.graph.savedPositions[loadId][i].y = CONDITION_GRAPH_CENTER_Y);
        }
    }
}
fn ConditionGraphDrawMonPic(listId: i16, loadId: u8) {
    let mut boxId: u16 = 0;
    let mut monId: u16 = 0;
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    if listId as i32
        == (if IsConditionMenuSearchMode() != 0 {
            crate::gl!(monListPtr.listCount) as i32
        } else {
            crate::gl!(monListPtr.listCount) as i32 - 1
        })
    {
        return;
    }
    boxId = crate::gl!(monListPtr.monData[listId].boxId) as u16;
    monId = crate::gl!(monListPtr.monData[listId].monId) as u16;
    let species: u16 = GetBoxOrPartyMonData(
        boxId,
        monId,
        MON_DATA_SPECIES_OR_EGG,
        crate::global::Link::NULL,
    ) as u16;
    let tid: u32 =
        GetBoxOrPartyMonData(boxId, monId, MON_DATA_OT_ID, crate::global::Link::NULL) as u32;
    let personality: u32 = GetBoxOrPartyMonData(
        boxId,
        monId,
        MON_DATA_PERSONALITY,
        crate::global::Link::NULL,
    ) as u32;
    LoadSpecialPokePic(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            ))[species],
        )
        .link()
        .r(),
        crate::global::Loan::to(crate::gl!(&menu.monPicGfx[loadId][0])).cast(),
        species as i32,
        personality,
        TRUE,
    );
    LZ77UnCompWram(
        GetMonSpritePalFromSpeciesAndPersonality(species, tid, personality),
        crate::global::Loan::to(crate::gl!(&menu.monPal[loadId][0])).cast(),
    );
}
pub fn GetMonListCount() -> u16 {
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    crate::gl!(monListPtr.listCount)
}
pub fn GetConditionGraphCurrentListIndex() -> u16 {
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    crate::gl!(monListPtr.currIndex)
}
pub fn GetConditionGraphPtr() -> crate::global::Link<ConditionGraph> {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::global::Loan::to(crate::gl!(&menu.graph))
}
#[unsafe(no_mangle)]
pub fn GetConditionGraphMenuCurrentLoadIndex() -> u8 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::gl!(menu.loadId) as u8
}
pub fn GetConditionGraphMenuToLoadListIndex() -> u8 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::gl!(menu.toLoadListIndex) as u8
}
pub fn GetConditionMonPicGfx(loadId: u8) -> crate::global::Link<u8> {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::global::Loan::to(crate::gl!(&menu.monPicGfx[loadId][0])).cast()
}
pub fn GetConditionMonPal(loadId: u8) -> crate::global::Link<u8> {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::global::Loan::to(crate::gl!(&menu.monPal[loadId][0])).cast()
}
pub fn GetConditionGraphMenuToLoadId() -> u8 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::gl!(menu.toLoadId) as u8
}
pub fn GetConditionMonNameText(loadId: u8) -> crate::global::Link<u8> {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::global::Loan::to(crate::gl!(&menu.nameText[loadId][0]))
}
pub fn GetConditionMonLocationText(loadId: u8) -> crate::global::Link<u8> {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::global::Loan::to(crate::gl!(&menu.locationText[loadId][0]))
}
pub fn GetConditionMonDataBuffer() -> u16 {
    let monListPtr: &crate::global::Global<PokenavMonList> =
        crate::global::Link::<PokenavMonList>::substruct(POKENAV_SUBSTRUCT_MON_LIST).r();
    crate::gl!(monListPtr.monData[crate::gl!(monListPtr.currIndex)].data)
}
pub fn IsConditionMenuSearchMode() -> u32 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    if crate::gl!(menu.inSearchMode) == TRUE {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn TryGetMonMarkId() -> u8 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    if crate::gl!(menu.inSearchMode) == TRUE {
        return crate::gl!(menu.monMarks[crate::gl!(menu.loadId)]);
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetNumConditionMonSparkles() -> u8 {
    let menu: &crate::global::Global<Pokenav_ConditionMenu> =
        crate::global::Link::<Pokenav_ConditionMenu>::substruct(
            POKENAV_SUBSTRUCT_CONDITION_GRAPH_MENU,
        )
        .r();
    crate::gl!(menu.numSparkles[crate::gl!(menu.loadId)])
}
