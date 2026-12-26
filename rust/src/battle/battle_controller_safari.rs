//! Translated from `src/battle_controller_safari.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    dead_code,
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::battle_anim_mons::{GetBattlerAtPosition, GetBattlerPosition, GetBattlerSide};
use crate::battle_controller_player::{
    ActionSelectionCreateCursorAt, ActionSelectionDestroyCursorAt,
};
use crate::battle_controllers::{
    BtlController_EmitOneReturnValue, BtlController_EmitTwoReturnValues,
    PrepareBufferDataTransferLink,
};
use crate::battle_gfx_sfx_util::{
    BattleStopLowHpSound, DecompressTrainerBackPic, InitAndLaunchSpecialAnimation,
    SpriteCB_TrainerSlideIn, TryHandleLaunchBattleTableAnimation,
};
use crate::battle_interface::{SetHealthboxSpriteVisible, UpdateHealthboxAttribute};
use crate::battle_intro::HandleIntroSlide;
use crate::battle_main::{
    BattleMainCB2, gActiveBattler, gBattle_BG0_X, gBattle_BG0_Y, gBattleControllerExecFlags,
    gBattleOutcome, gBattleSpritesDataPtr, gBattleTypeFlags, gBattlerControllerFuncs,
    gBattlerInMenuId, gDoingBattleAnim, gIntroSlideFlags, gPreBattleCallback1,
};
use crate::battle_main::{
    gActionSelectionCursor, gBattleBufferA, gBattlerPartyIndexes, gBattlerSpriteIds,
    gDisplayedStringBattle, gHealthboxSpriteIds,
};
use crate::battle_message::{
    BattlePutTextOnWindow, BattleStringExpandPlaceholdersToDisplayedString, BufferStringBattle,
};
use crate::bg::IsDma3ManagerBusyWithBgCopy;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::item_menu::gSpecialVar_ItemId;
use crate::link::GetMultiplayerId;
use crate::palette::{BeginFastPaletteFade, BeginNormalPaletteFade, gPaletteFade};
use crate::pokeball::StartHealthboxSlideIn;
use crate::pokeblock::OpenPokeblockCaseInBattle;
use crate::pokemon::{
    GetMonData2, SetMultiuseSpriteTemplateToTrainerBack, gMultiuseSpriteTemplate, gPlayerParty,
};
use crate::sound::{
    FadeOutMapMusic, PlayBGM, PlayCry_Normal, PlayFanfare, PlaySE, PlaySE12WithPanning,
};
use crate::sprite::CreateSprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::text::IsTextPrinterActive;
#[allow(unused_imports)]
use crate::types::*;
use crate::util::gBitTable;
use crate::window::FreeAllWindowBuffers;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// The C's names for task and sprite data slots.
const sSpeedX: usize = 0;
// Data tables (translate with cdata.py): sSafariBufferCommands

static sSafariBufferCommands: Table<CArray<Option<fn()>, 57>> =
    Table((&raw const crate::data::battle_controller_safari::sSafariBufferCommands).cast());

fn SpriteCB_Null4() {}
pub fn SetControllerToSafari() {
    {
        let gl_i0 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i0] = Some(SafariBufferRunCommand))
    };
}
pub(crate) fn SafariBufferRunCommand() {
    if gBattleControllerExecFlags.get()
        & (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))[gActiveBattler.get()]
        != 0
    {
        if ({
            let gl_i1 = gActiveBattler.get();
            crate::gl!(gBattleBufferA[gl_i1][0])
        }) < 57
        {
            sSafariBufferCommands[{
                let gl_i2 = gActiveBattler.get();
                crate::gl!(gBattleBufferA[gl_i2][0])
            }]
            .unwrap_or_else(|| crate::c::missing())();
        } else {
            SafariBufferExecCompleted();
        }
    }
}
pub(crate) fn HandleInputChooseAction() {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        match {
            let gl_i3 = gActiveBattler.get();
            crate::gl!(gActionSelectionCursor[gl_i3])
        } {
            0 => {
                BtlController_EmitTwoReturnValues(B_COMM_TO_ENGINE, B_ACTION_SAFARI_BALL, 0);
            }
            1 => {
                BtlController_EmitTwoReturnValues(B_COMM_TO_ENGINE, B_ACTION_SAFARI_POKEBLOCK, 0);
            }
            2 => {
                BtlController_EmitTwoReturnValues(B_COMM_TO_ENGINE, B_ACTION_SAFARI_GO_NEAR, 0);
            }
            3 => {
                BtlController_EmitTwoReturnValues(B_COMM_TO_ENGINE, B_ACTION_SAFARI_RUN, 0);
            }
            _ => {}
        }
        SafariBufferExecCompleted();
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 {
        if ({
            let gl_i4 = gActiveBattler.get();
            crate::gl!(gActionSelectionCursor[gl_i4])
        }) as i32
            & 1
            != 0
        {
            PlaySE(SE_SELECT);
            ActionSelectionDestroyCursorAt({
                let gl_i5 = gActiveBattler.get();
                crate::gl!(gActionSelectionCursor[gl_i5])
            });
            {
                let gl_i6 = gActiveBattler.get();
                crate::gl!(gActionSelectionCursor[gl_i6] ^= 1)
            };
            ActionSelectionCreateCursorAt(
                {
                    let gl_i7 = gActiveBattler.get();
                    crate::gl!(gActionSelectionCursor[gl_i7])
                },
                0,
            );
        }
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 {
        if ({
            let gl_i8 = gActiveBattler.get();
            crate::gl!(gActionSelectionCursor[gl_i8])
        }) as i32
            & 1
            == 0
        {
            PlaySE(SE_SELECT);
            ActionSelectionDestroyCursorAt({
                let gl_i9 = gActiveBattler.get();
                crate::gl!(gActionSelectionCursor[gl_i9])
            });
            {
                let gl_i10 = gActiveBattler.get();
                crate::gl!(gActionSelectionCursor[gl_i10] ^= 1)
            };
            ActionSelectionCreateCursorAt(
                {
                    let gl_i11 = gActiveBattler.get();
                    crate::gl!(gActionSelectionCursor[gl_i11])
                },
                0,
            );
        }
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
        if ({
            let gl_i12 = gActiveBattler.get();
            crate::gl!(gActionSelectionCursor[gl_i12])
        }) as i32
            & 2
            != 0
        {
            PlaySE(SE_SELECT);
            ActionSelectionDestroyCursorAt({
                let gl_i13 = gActiveBattler.get();
                crate::gl!(gActionSelectionCursor[gl_i13])
            });
            {
                let gl_i14 = gActiveBattler.get();
                crate::gl!(gActionSelectionCursor[gl_i14] ^= 2)
            };
            ActionSelectionCreateCursorAt(
                {
                    let gl_i15 = gActiveBattler.get();
                    crate::gl!(gActionSelectionCursor[gl_i15])
                },
                0,
            );
        }
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
        && crate::gl!(@at crate::battle_main::gActionSelectionCursor;[gActiveBattler.get()]) as i32
            & 2
            == 0
    {
        PlaySE(SE_SELECT);
        ActionSelectionDestroyCursorAt({
            let gl_i16 = gActiveBattler.get();
            crate::gl!(gActionSelectionCursor[gl_i16])
        });
        {
            let gl_i17 = gActiveBattler.get();
            crate::gl!(gActionSelectionCursor[gl_i17] ^= 2)
        };
        ActionSelectionCreateCursorAt(
            {
                let gl_i18 = gActiveBattler.get();
                crate::gl!(gActionSelectionCursor[gl_i18])
            },
            0,
        );
    }
}
pub(crate) fn CompleteOnBattlerSpriteCallbackDummy() {
    if crate::gl!(
        gSprites[{
            let gl_i19 = gActiveBattler.get();
            crate::gl!(gBattlerSpriteIds[gl_i19])
        }]
        .callback
    ) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
    {
        SafariBufferExecCompleted();
    }
}
pub(crate) fn CompleteOnInactiveTextPrinter() {
    if IsTextPrinterActive(B_WIN_MSG) == 0 {
        SafariBufferExecCompleted();
    }
}
pub(crate) fn CompleteOnHealthboxSpriteCallbackDummy() {
    if crate::gl!(
        gSprites[{
            let gl_i20 = gActiveBattler.get();
            crate::gl!(gHealthboxSpriteIds[gl_i20])
        }]
        .callback
    ) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
    {
        SafariBufferExecCompleted();
    }
}
pub(crate) fn SafariSetBattleEndCallbacks() {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!(gMain.set_inBattle(FALSE));
        crate::gl!(gMain.callback1 = crate::gl!(gPreBattleCallback1));
        SetMainCallback2(crate::gl!(gMain.savedCallback));
    }
}
pub(crate) fn CompleteOnSpecialAnimDone() {
    if gDoingBattleAnim.get() == 0
        || crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(gActiveBattler.get())
                .r())
            .specialAnimActive()
        ) == 0
    {
        SafariBufferExecCompleted();
    }
}
pub(crate) fn SafariOpenPokeblockCase() {
    if crate::gl!(gPaletteFade.active()) == 0 {
        {
            let gl_i21 = gActiveBattler.get();
            crate::gl!(gBattlerControllerFuncs[gl_i21] = Some(CompleteWhenChosePokeblock))
        };
        FreeAllWindowBuffers();
        OpenPokeblockCaseInBattle();
    }
}
pub(crate) fn CompleteWhenChosePokeblock() {
    if crate::gl!(gMain.callback2) == Some(BattleMainCB2 as fn())
        && crate::gl!(gPaletteFade.active()) == 0
    {
        BtlController_EmitOneReturnValue(B_COMM_TO_ENGINE, gSpecialVar_ItemId.get());
        SafariBufferExecCompleted();
    }
}
pub(crate) fn CompleteOnFinishedBattleAnimation() {
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(gActiveBattler.get())
            .r())
        .animFromTableActive()
    ) == 0
    {
        SafariBufferExecCompleted();
    }
}
fn SafariBufferExecCompleted() {
    {
        let gl_i22 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i22] = Some(SafariBufferRunCommand))
    };
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK != 0 {
        let mut playerId: u8 = GetMultiplayerId();
        PrepareBufferDataTransferLink(
            B_COMM_CONTROLLER_IS_DONE,
            4,
            crate::global::Loan::of(&mut playerId),
        );
        {
            let gl_i23 = gActiveBattler.get();
            crate::gl!(gBattleBufferA[gl_i23][0] = CONTROLLER_TERMINATOR_NOP)
        };
    } else {
        gBattleControllerExecFlags
            .set(gBattleControllerExecFlags.get() & (!gBitTable[gActiveBattler.get()]));
    }
}
pub(crate) fn CompleteOnFinishedStatusAnimation() {
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(gActiveBattler.get())
            .r())
        .statusAnimActive()
    ) == 0
    {
        SafariBufferExecCompleted();
    }
}
pub(crate) fn SafariHandleGetMonData() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleGetRawMonData() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleSetMonData() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleSetRawMonData() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleLoadMonSprite() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleSwitchInAnim() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleReturnMonToBall() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleDrawTrainerPic() {
    DecompressTrainerBackPic(
        crate::gl!((crate::save_blocks::save2()).playerGender) as u16,
        gActiveBattler.get(),
    );
    SetMultiuseSpriteTemplateToTrainerBack(
        crate::gl!((crate::save_blocks::save2()).playerGender) as u16,
        GetBattlerPosition(gActiveBattler.get()),
    );
    {
        let gl_v = CreateSprite(
            crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
            80,
            (8 - (*crate::c::view::<CArray<MonCoords, 0>, _>(
                &crate::data::data_tables::gTrainerBackPicCoords,
            ))[crate::gl!((crate::save_blocks::save2()).playerGender)]
            .size as i16)
                * 4
                + 80,
            30,
        );
        let gl_i24 = gActiveBattler.get();
        crate::gl!(gBattlerSpriteIds[gl_i24] = gl_v)
    };
    crate::gl!(
        gSprites[{
            let gl_i25 = gActiveBattler.get();
            crate::gl!(gBattlerSpriteIds[gl_i25])
        }]
        .oam
        .set_paletteNum(gActiveBattler.get() as u16)
    );
    crate::gl!(
        gSprites[{
            let gl_i26 = gActiveBattler.get();
            crate::gl!(gBattlerSpriteIds[gl_i26])
        }]
        .x2 = DISPLAY_WIDTH as i16
    );
    crate::gl!(
        gSprites[{
            let gl_i27 = gActiveBattler.get();
            crate::gl!(gBattlerSpriteIds[gl_i27])
        }]
        .data[sSpeedX] = -2
    );
    crate::gl!(
        gSprites[{
            let gl_i28 = gActiveBattler.get();
            crate::gl!(gBattlerSpriteIds[gl_i28])
        }]
        .callback = Some(SpriteCB_TrainerSlideIn)
    );
    {
        let gl_i29 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i29] = Some(CompleteOnBattlerSpriteCallbackDummy))
    };
}
pub(crate) fn SafariHandleTrainerSlide() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleTrainerSlideBack() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleFaintAnimation() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandlePaletteFade() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleSuccessBallThrowAnim() {
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballThrowCaseId =
            BALL_3_SHAKES_SUCCESS
    );
    gDoingBattleAnim.set(TRUE);
    InitAndLaunchSpecialAnimation(
        gActiveBattler.get(),
        gActiveBattler.get(),
        GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT),
        B_ANIM_BALL_THROW_WITH_TRAINER,
    );
    {
        let gl_i30 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i30] = Some(CompleteOnSpecialAnimDone))
    };
}
pub(crate) fn SafariHandleBallThrowAnim() {
    let ballThrowCaseId: u8 = {
        let gl_i31 = gActiveBattler.get();
        crate::gl!(gBattleBufferA[gl_i31][1])
    };
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballThrowCaseId =
            ballThrowCaseId
    );
    gDoingBattleAnim.set(TRUE);
    InitAndLaunchSpecialAnimation(
        gActiveBattler.get(),
        gActiveBattler.get(),
        GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT),
        B_ANIM_BALL_THROW_WITH_TRAINER,
    );
    {
        let gl_i32 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i32] = Some(CompleteOnSpecialAnimDone))
    };
}
pub(crate) fn SafariHandlePause() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleMoveAnimation() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandlePrintString() {
    gBattle_BG0_X.set(0);
    gBattle_BG0_Y.set(0);
    let stringId: crate::global::Loan<'_, u16> = crate::global::Loan::to(
        crate::gl!(&@at crate::battle_main::gBattleBufferA;[gActiveBattler.get()][2]),
    )
    .cast();
    BufferStringBattle(*stringId);
    BattlePutTextOnWindow(
        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
        B_WIN_MSG,
    );
    {
        let gl_i33 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i33] = Some(CompleteOnInactiveTextPrinter))
    };
}
pub(crate) fn SafariHandlePrintSelectionString() {
    if GetBattlerSide(gActiveBattler.get()) == B_SIDE_PLAYER {
        SafariHandlePrintString();
    } else {
        SafariBufferExecCompleted();
    }
}
pub(crate) fn HandleChooseActionAfterDma3() {
    if IsDma3ManagerBusyWithBgCopy() == 0 {
        gBattle_BG0_X.set(0);
        gBattle_BG0_Y.set(DISPLAY_HEIGHT);
        {
            let gl_i34 = gActiveBattler.get();
            crate::gl!(gBattlerControllerFuncs[gl_i34] = Some(HandleInputChooseAction))
        };
    }
}
pub(crate) fn SafariHandleChooseAction() {
    {
        let gl_i35 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i35] = Some(HandleChooseActionAfterDma3))
    };
    BattlePutTextOnWindow(
        crate::global::Link::table(&crate::data::battle_message::gText_SafariZoneMenu),
        B_WIN_ACTION_MENU,
    );
    for i in 0..4i32 {
        ActionSelectionDestroyCursorAt(i as u8);
    }
    ActionSelectionCreateCursorAt(
        {
            let gl_i36 = gActiveBattler.get();
            crate::gl!(gActionSelectionCursor[gl_i36])
        },
        0,
    );
    BattleStringExpandPlaceholdersToDisplayedString(crate::global::Link::table(
        &crate::data::battle_message::gText_WhatWillPkmnDo2,
    ));
    BattlePutTextOnWindow(
        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
        B_WIN_ACTION_PROMPT,
    );
}
pub(crate) fn SafariHandleYesNoBox() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleChooseMove() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleChooseItem() {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
    {
        let gl_i37 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i37] = Some(SafariOpenPokeblockCase))
    };
    gBattlerInMenuId.set(gActiveBattler.get());
}
pub(crate) fn SafariHandleChoosePokemon() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleCmd23() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleHealthBarUpdate() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleExpUpdate() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleStatusIconUpdate() {
    UpdateHealthboxAttribute(
        {
            let gl_i38 = gActiveBattler.get();
            crate::gl!(gHealthboxSpriteIds[gl_i38])
        },
        crate::gl!(
            &gPlayerParty[{
                let gl_i39 = gActiveBattler.get();
                crate::gl!(gBattlerPartyIndexes[gl_i39])
            }]
        ),
        HEALTHBOX_SAFARI_BALLS_TEXT,
    );
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleStatusAnimation() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleStatusXor() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleDataTransfer() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleDMA3Transfer() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandlePlayBGM() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleCmd32() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleTwoReturnValues() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleChosenMonReturnValue() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleOneReturnValue() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleOneReturnValue_Duplicate() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleClearUnkVar() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleSetUnkVar() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleClearUnkFlag() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleToggleUnkFlag() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleHitAnimation() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleCantSwitch() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandlePlaySE() {
    let mut pan: i8 = 0;
    if GetBattlerSide(gActiveBattler.get()) == B_SIDE_PLAYER {
        pan = SOUND_PAN_ATTACKER;
    } else {
        pan = SOUND_PAN_TARGET;
    }
    PlaySE12WithPanning(
        ({
            let gl_i40 = gActiveBattler.get();
            crate::gl!(gBattleBufferA[gl_i40][1])
        }) as u16
            | (({
                let gl_i41 = gActiveBattler.get();
                crate::gl!(gBattleBufferA[gl_i41][2])
            }) as u16)
                << 8,
        pan,
    );
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandlePlayFanfareOrBGM() {
    if ({
        let gl_i42 = gActiveBattler.get();
        crate::gl!(gBattleBufferA[gl_i42][3])
    }) != 0
    {
        BattleStopLowHpSound();
        PlayBGM(
            ({
                let gl_i43 = gActiveBattler.get();
                crate::gl!(gBattleBufferA[gl_i43][1])
            }) as u16
                | (({
                    let gl_i44 = gActiveBattler.get();
                    crate::gl!(gBattleBufferA[gl_i44][2])
                }) as u16)
                    << 8,
        );
    } else {
        PlayFanfare(
            ({
                let gl_i45 = gActiveBattler.get();
                crate::gl!(gBattleBufferA[gl_i45][1])
            }) as u16
                | (({
                    let gl_i46 = gActiveBattler.get();
                    crate::gl!(gBattleBufferA[gl_i46][2])
                }) as u16)
                    << 8,
        );
    }
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleFaintingCry() {
    let species: u16 = GetMonData2(
        crate::gl!(
            &gPlayerParty[{
                let gl_i47 = gActiveBattler.get();
                crate::gl!(gBattlerPartyIndexes[gl_i47])
            }]
        ),
        MON_DATA_SPECIES,
    ) as u16;
    PlayCry_Normal(species, 25);
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleIntroSlide() {
    HandleIntroSlide({
        let gl_i48 = gActiveBattler.get();
        crate::gl!(gBattleBufferA[gl_i48][1])
    });
    gIntroSlideFlags.set(gIntroSlideFlags.get() | (1));
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleIntroTrainerBallThrow() {
    UpdateHealthboxAttribute(
        {
            let gl_i49 = gActiveBattler.get();
            crate::gl!(gHealthboxSpriteIds[gl_i49])
        },
        crate::gl!(
            &gPlayerParty[{
                let gl_i50 = gActiveBattler.get();
                crate::gl!(gBattlerPartyIndexes[gl_i50])
            }]
        ),
        HEALTHBOX_SAFARI_ALL_TEXT,
    );
    StartHealthboxSlideIn(gActiveBattler.get());
    SetHealthboxSpriteVisible({
        let gl_i51 = gActiveBattler.get();
        crate::gl!(gHealthboxSpriteIds[gl_i51])
    });
    {
        let gl_i52 = gActiveBattler.get();
        crate::gl!(gBattlerControllerFuncs[gl_i52] = Some(CompleteOnHealthboxSpriteCallbackDummy))
    };
}
pub(crate) fn SafariHandleDrawPartyStatusSummary() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleHidePartyStatusSummary() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleEndBounceEffect() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleSpriteInvisibility() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleBattleAnimation() {
    let animationId: u8 = {
        let gl_i53 = gActiveBattler.get();
        crate::gl!(gBattleBufferA[gl_i53][1])
    };
    let argument: u16 = ({
        let gl_i54 = gActiveBattler.get();
        crate::gl!(gBattleBufferA[gl_i54][2])
    }) as u16
        | (({
            let gl_i55 = gActiveBattler.get();
            crate::gl!(gBattleBufferA[gl_i55][3])
        }) as u16)
            << 8;
    if TryHandleLaunchBattleTableAnimation(
        gActiveBattler.get(),
        gActiveBattler.get(),
        gActiveBattler.get(),
        animationId,
        argument,
    ) != 0
    {
        SafariBufferExecCompleted();
    } else {
        {
            let gl_i56 = gActiveBattler.get();
            crate::gl!(gBattlerControllerFuncs[gl_i56] = Some(CompleteOnFinishedBattleAnimation))
        };
    }
}
pub(crate) fn SafariHandleLinkStandbyMsg() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleResetActionMoveSelection() {
    SafariBufferExecCompleted();
}
pub(crate) fn SafariHandleEndLinkBattle() {
    gBattleOutcome.set({
        let gl_i57 = gActiveBattler.get();
        crate::gl!(gBattleBufferA[gl_i57][1])
    });
    FadeOutMapMusic(5);
    BeginFastPaletteFade(3);
    SafariBufferExecCompleted();
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK != 0
        && gBattleTypeFlags.get() & BATTLE_TYPE_IS_MASTER == 0
    {
        {
            let gl_i58 = gActiveBattler.get();
            crate::gl!(gBattlerControllerFuncs[gl_i58] = Some(SafariSetBattleEndCallbacks))
        };
    }
}
pub(crate) fn SafariCmdEnd() {}
