//! Translated from `src/union_room.c` by tools/rustport/c2rs.py.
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
    clippy::self_assignment,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::battle_main::gBattleTypeFlags;
use crate::berry_crush::StartBerryCrush;
use crate::bg::{CopyBgTilemapBufferToVram, FillBgTilemapBufferRect};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::cable_club::{AreBattleTowerLinkSpeciesSame, CB2_ReturnFromCableClubBattle};
#[allow(unused_imports)]
use crate::consts::*;
use crate::dodrio_berry_picking::StartDodrioBerryPicking;
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::dynamic_placeholder_text_util::{
    DynamicPlaceholderTextUtil_ExpandPlaceholders, DynamicPlaceholderTextUtil_SetPlaceholderPtr,
};
use crate::easy_chat::CopyEasyChatWord;
use crate::event_data::VarSet;
use crate::event_object_lock::{FreezeObjects_WaitForPlayer, UnionRoom_UnlockPlayerAndChatPartner};
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_Result};
use crate::field_control_avatar::SetCableClubWarp;
use crate::field_player_avatar::{GetXYCoordsOneStepInFrontOfPlayer, gPlayerAvatar};
use crate::field_screen_effect::FieldCB_ContinueScriptUnionRoom;
use crate::field_weather::FadeScreen;
use crate::international_string_util::GetStringRightAlignXOffset;
use crate::librfu_rfu::gRfuLinkStatus;
use crate::link::{
    GetBlockReceivedStatus, GetLinkPlayerCount, GetLinkPlayerCountAsBitFlags, GetMultiplayerId,
    IsLinkTaskFinished, OpenLink, ResetBlockReceivedFlags, SendBlock, SendBlockRequest,
    SetCloseLinkCallback, SetLinkStandbyCallback, SetWirelessCommType1, gLinkPlayers,
    gReceivedRemoteLinkPlayers,
};
use crate::link::{gBlockRecvBuffer, gBlockSendBuffer, gRecvCmds};
use crate::link_rfu_2::{
    CreateTask_RfuReconnectWithParent, GetHostRfuGameData, GetLinkPlayerInfoFlags,
    GetOtherPlayersInfoFlags, HasTrainerLeftPartnersList, InitializeRfuLinkManager_EnterUnionRoom,
    InitializeRfuLinkManager_JoinGroup, InitializeRfuLinkManager_LinkLeader,
    IsRfuCommunicatingWithAllChildren, IsUnionRoomListenTaskActive,
    LinkRfu_CreateConnectionAsParent, LinkRfu_Shutdown, LinkRfu_StopManagerAndFinalizeSlots,
    LinkRfu_StopManagerBeforeEnteringChat, LmanAcceptSlotFlagIsNotZero,
    RequestDisconnectSlotByTrainerNameAndId, ResetHostRfuGameData, Rfu_DisconnectPlayerById,
    Rfu_SendPacket, RfuGetStatus, RfuHasErrored, RfuSetIgnoreError, RfuSetStatus,
    RfuTryDisconnectLeavingChildren, SendLeaveGroupNotice, SendRfuStatusToPartner,
    SetHostRfuGameData, SetHostRfuWonderFlags, SetTradeBoardRegisteredMonInfo,
    StopUnionRoomLinkManager, TryConnectToUnionRoomParent, UpdateGameData_GroupLockedIn,
    UpdateGameData_SetActivity, WaitRfuState, WaitSendRfuStatusToPartner,
};
use crate::link_rfu_3::{
    CopyHostRfuGameDataAndUsername, CreateWirelessStatusIndicatorSprite,
    DestroyWirelessStatusIndicatorSprite, LoadWirelessStatusIndicatorSpriteGfx,
    PlayerHasMetTrainerBefore, Rfu_GetCompatiblePlayerData, Rfu_GetWonderDistributorPlayerData,
    SaveLinkTrainerNames,
};
use crate::list_menu::{
    DestroyListMenuTask, ListMenu_ProcessInput, ListMenuInit, RedrawListMenu,
    gMultiuseListMenuTemplate,
};
use crate::load_save::{LoadPlayerBag, SavePlayerParty};
use crate::menu::{
    AddTextPrinterForMessage_2, AddTextPrinterWithCustomSpeedForMessage, BlitMenuInfoIcon,
    ClearStdWindowAndFrame, DisplayYesNoMenuDefaultYes, DrawDialogueFrame, DrawStdWindowFrame,
    EraseYesNoWindow, ListMenuLoadStdPalAt, LoadMessageBoxAndBorderGfx,
    Menu_ProcessInputNoWrapClearOnChoose, RunTextPrintersAndIsPrinter0Active,
};
use crate::mystery_gift::{
    GetWonderCardFlagID, MysteryGift_DisableStats, MysteryGift_TryEnableStatsByFlagId,
};
use crate::mystery_gift_menu::{
    DoMysteryGiftYesNo, GetMysteryGiftBaseBlock, MG_AddMessageTextPrinter, MG_DrawTextBorder,
    PrintMysteryGiftMenuMessage,
};
use crate::overworld::{
    CB2_LoadMap, CB2_ReturnToField, CB2_ReturnToFieldCableClub, CleanupOverworldWindowsAndTilemaps,
    IncrementGameStat, SetDynamicWarpWithCoords, SetWarpDestination, WarpIntoMap, gFieldCallback,
    gFieldLinkPlayerCount, gLocalLinkPlayerId,
};
use crate::palette::{BeginNormalPaletteFade, UpdatePaletteFade, gPaletteFade};
use crate::party_menu::gSelectedOrderFromParty;
use crate::party_menu::{
    ChooseMonForTradingBoard, GetCursorSelectionMonId, GetPartyMenuType,
    InitChooseHalfPartyForBattle,
};
use crate::pokemon::{
    GetMonData2, GetMonData3, GetUnionRoomTrainerClass, PlayBattleBGM, gEnemyParty, gPlayerParty,
    gPlayerPartyCount,
};
use crate::pokemon_jump::StartPokemonJump;
use crate::random::Random;
use crate::script::{
    ArePlayerFieldControlsLocked, LockPlayerFieldControls, ScriptContext_Enable,
    ScriptContext_IsEnabled, UnlockPlayerFieldControls,
};
use crate::script_pokemon_util::HealPlayerParty;
use crate::sound::PlaySE;
use crate::sprite::{AnimateSprites, BuildOamBuffer};
use crate::start_menu::Task_ShowStartMenu;
use crate::string_util::ConvertInternationalString;
use crate::string_util::{
    ConvertIntToDecimalStringN, StringAppend, StringCopy, StringCopy_PlayerName,
    StringExpandPlaceholders,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::gTasks;
use crate::task::{DestroyTask, RunTasks};
use crate::task::{task_get, task_set};
use crate::text::AddTextPrinter;
use crate::text::RunTextPrinters;
use crate::trade::gSelectedTradeMonPositions;
use crate::trade::{CB2_LinkTrade, CB2_StartCreateTradeMenu, gTradeMail};
use crate::trainer_card::{
    CopyTrainerCardData, ShowTrainerCardInLink, TrainerCard_GenerateCardForLinkPlayer,
    gTrainerCards,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room_battle::CB2_UnionRoomBattle;
use crate::union_room_chat::EnterUnionRoomChat;
use crate::union_room_player_avatar::{
    CreateUnionRoomPlayerSprites, DestroyUnionRoomPlayerObjects, DestroyUnionRoomPlayerSprites,
    HandleUnionRoomPlayerRefresh, InitUnionRoomPlayerObjects, ScheduleUnionRoomPlayerRefresh,
    SetTilesAroundUnionRoomPlayersPassable, TryInteractWithUnionRoomMember,
    UpdateUnionRoomMemberFacing,
};
use crate::window::AddWindow;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `Intl_GetListMenuWidth` with this module's view of its types.
#[inline]
fn Intl_GetListMenuWidth(a0: crate::global::Loan<'_, ListMenuTemplate>) -> i32 {
    crate::international_string_util::Intl_GetListMenuWidth(a0.rom().cast())
}
// Data tables (translate with cdata.py): sText_EmptyString sText_Colon sText_ID sText_PleaseStartOver sText_WirelessSearchCanceled sText_AwaitingCommunucation2 sText_AwaitingCommunication sText_AwaitingLinkPressStart sJPText_SingleBattle sJPText_DoubleBattle sJPText_MultiBattle sJPText_TradePokemon sJPText_Chat sJPText_DistWonderCard sJPText_DistWonderNews sJPText_DistMysteryEvent sJPText_HoldPokemonJump sJPText_HoldBerryCrush sJPText_HoldBerryPicking sJPText_HoldSpinTrade sJPText_HoldSpinShop sJPLinkGroupActionTexts sText_1PlayerNeeded sText_2PlayersNeeded sText_3PlayersNeeded sText_4PlayersNeeded sText_2PlayerMode sText_3PlayerMode sText_4PlayerMode sText_5PlayerMode sPlayersNeededOrModeTexts sText_BButtonCancel sJPText_SearchingForParticipants sText_PlayerContactedYouForXAccept sText_PlayerContactedYouShareX sText_PlayerContactedYouAddToMembers sText_AreTheseMembersOK sText_CancelModeWithTheseMembers sText_AnOKWasSentToPlayer sText_OtherTrainerUnavailableNow sText_CantTransmitTrainerTooFar sText_TrainersNotReadyYet sCantTransmitToTrainerTexts sText_ModeWithTheseMembersWillBeCanceled sText_MemberNoLongerAvailable sPlayerUnavailableTexts sText_TrainerAppearsUnavailable sText_PlayerSentBackOK sText_PlayerOKdRegistration sText_PlayerRepliedNo sText_AwaitingOtherMembers sText_QuitBeingMember sText_StoppedBeingMember sPlayerDisconnectedTexts sText_WirelessLinkEstablished sText_WirelessLinkDropped sText_LinkWithFriendDropped sText_PlayerRepliedNo2 sLinkDroppedTexts sText_DoYouWantXMode sText_DoYouWantXMode2 sDoYouWantModeTexts sText_CommunicatingPleaseWait sText_AwaitingPlayersResponseAboutTrade sText_Communicating sText_CommunicatingWithPlayer sText_PleaseWaitAWhile sCommunicatingWaitTexts sText_HiDoSomethingMale sText_HiDoSomethingFemale sText_HiDoSomethingAgainMale sText_HiDoSomethingAgainFemale sHiDoSomethingTexts sText_DoSomethingMale sText_DoSomethingFemale sText_DoSomethingAgainMale sText_DoSomethingAgainFemale sDoSomethingTexts sText_SomebodyHasContactedYou sText_PlayerHasContactedYou sPlayerContactedYouTexts sText_AwaitingResponseFromTrainer sText_AwaitingResponseFromPlayer sAwaitingResponseTexts sText_ShowTrainerCard sText_BattleChallenge sText_ChatInvitation sText_OfferToTradeMon sText_OfferToTradeEgg sText_ChatDropped sText_OfferDeclined1 sText_OfferDeclined2 sText_ChatEnded sInvitationTexts sText_JoinChatMale sText_PlayerJoinChatMale sText_JoinChatFemale sText_PlayerJoinChatFemale sJoinChatTexts sText_TrainerAppearsBusy sText_WaitForBattleMale sText_WaitForChatMale sText_ShowTrainerCardMale sText_WaitForBattleFemale sText_WaitForChatFemale sText_ShowTrainerCardFemale sText_WaitOrShowCardTexts sText_WaitForChatMale2 sText_DoneWaitingBattleMale sText_DoneWaitingChatMale sText_DoneWaitingBattleFemale sText_DoneWaitingChatFemale sText_TradeWillBeStarted sText_BattleWillBeStarted sText_EnteringChat sStartActivityTexts sText_BattleDeclinedMale sText_BattleDeclinedFemale sBattleDeclinedTexts sText_ShowTrainerCardDeclinedMale sText_ShowTrainerCardDeclinedFemale sShowTrainerCardDeclinedTexts sText_IfYouWantToDoSomethingMale sText_IfYouWantToDoSomethingFemale sIfYouWantToDoSomethingTexts sText_TrainerBattleBusy sText_NeedTwoMonsOfLevel30OrLower1 sText_NeedTwoMonsOfLevel30OrLower2 sText_DeclineChatMale stext_DeclineChatFemale sDeclineChatTexts sText_ChatDeclinedMale sText_ChatDeclinedFemale sChatDeclinedTexts sText_YoureToughMale sText_UsedGoodMoveMale sText_BattleSurpriseMale sText_SwitchedMonsMale sText_YoureToughFemale sText_UsedGoodMoveFemale sText_BattleSurpriseFemale sText_SwitchedMonsFemale sBattleReactionTexts sText_LearnedSomethingMale sText_ThatsFunnyMale sText_RandomChatMale1 sText_RandomChatMale2 sText_LearnedSomethingFemale sText_ThatsFunnyFemale sText_RandomChatFemale1 sText_RandomChatFemale2 sChatReactionTexts sText_ShowedTrainerCardMale1 sText_ShowedTrainerCardMale2 sText_ShowedTrainerCardFemale1 sText_ShowedTrainerCardFemale2 sTrainerCardReactionTexts sText_MaleTraded1 sText_MaleTraded2 sText_FemaleTraded1 sText_FemaleTraded2 sTradeReactionTexts sText_XCheckedTradingBoard sText_RegisterMonAtTradingBoard sText_TradingBoardInfo sText_ThankYouForRegistering sText_NobodyHasRegistered sText_ChooseRequestedMonType sText_WhichMonWillYouOffer sText_RegistrationCanceled sText_RegistrationCompleted sText_TradeCanceled sText_CancelRegistrationOfMon sText_CancelRegistrationOfEgg sText_RegistrationCanceled2 sText_TradeTrainersWillBeListed sText_ChooseTrainerToTradeWith2 sText_AskTrainerToMakeTrade sText_AwaitingResponseFromTrainer2 sText_NotRegisteredAMonForTrade sText_DontHaveTypeTrainerWants sText_DontHaveEggTrainerWants sText_PlayerCantTradeForYourMon sText_CantTradeForPartnersMon sCantTradeMonTexts sText_TradeOfferRejected sText_EggTrade sText_ChooseJoinCancel sText_ChooseTrainer sText_ChooseTrainerSingleBattle sText_ChooseTrainerDoubleBattle sText_ChooseLeaderMultiBattle sText_ChooseTrainerToTradeWith sText_ChooseTrainerToShareWonderCards sText_ChooseTrainerToShareWonderNews sText_ChooseLeaderPokemonJump sText_ChooseLeaderBerryCrush sText_ChooseLeaderBerryPicking sText_ChooseLeaderBerryBlender sText_ChooseLeaderRecordCorner sText_ChooseLeaderCoolContest sText_ChooseLeaderBeautyContest sText_ChooseLeaderCuteContest sText_ChooseLeaderSmartContest sText_ChooseLeaderToughContest sText_ChooseLeaderBattleTowerLv50 sText_ChooseLeaderBattleTowerOpenLv sChooseTrainerTexts sText_SearchingForWirelessSystemWait sText_MustHaveTwoMonsForDoubleBattle sText_AwaitingPlayersResponse sText_PlayerHasBeenAskedToRegisterYouPleaseWait sText_AwaitingResponseFromWirelessSystem sText_PleaseWaitForOtherTrainersToGather sText_NoCardsSharedRightNow sText_NoNewsSharedRightNow sNoWonderSharedTexts sText_Battle sText_Chat2 sText_Greetings sText_Exit sText_Exit2 sText_Info sText_NameWantedOfferLv sText_SingleBattle sText_DoubleBattle sText_MultiBattle sText_PokemonTrades sText_Chat sText_Cards sText_WonderCards sText_WonderNews sText_PokemonJump sText_BerryCrush sText_BerryPicking sText_Search sText_BerryBlender sText_RecordCorner sText_CoolContest sText_BeautyContest sText_CuteContest sText_SmartContest sText_ToughContest sText_BattleTowerLv50 sText_BattleTowerOpenLv sText_ItsNormalCard sText_ItsBronzeCard sText_ItsCopperCard sText_ItsSilverCard sText_ItsGoldCard sCardColorTexts sText_TrainerCardInfoPage1 sText_TrainerCardInfoPage2 sText_GladToMeetYouMale sText_GladToMeetYouFemale sGladToMeetYouTexts sText_FinishedCheckingPlayersTrainerCard sLinkGroupActivityNameTexts sWindowTemplate_BButtonCancel sLinkGroupToActivityAndCapacity sWindowTemplate_PlayerList sWindowTemplate_5PlayerList sWindowTemplate_NumPlayerMode sPossibleGroupMembersListMenuItems sListMenuTemplate_PossibleGroupMembers sWindowTemplate_GroupList sWindowTemplate_PlayerNameAndId sUnionRoomGroupsMenuItems sListMenuTemplate_UnionRoomGroups sWindowTemplate_InviteToActivity sInviteToActivityMenuItems sListMenuTemplate_InviteToActivity sWindowTemplate_RegisterForTrade sRegisterForTradeListMenuItems sListMenuTemplate_RegisterForTrade sWindowTemplate_TradingBoardRequestType sTradingBoardTypes sMenuTemplate_TradingBoardRequestType sWindowTemplate_TradingBoardHeader sWindowTemplate_TradingBoardMain sTradeBoardListMenuItems sTradeBoardListMenuTemplate sWindowTemplate_Unused sEmptyListMenuItems sEmptyListMenuTemplate sUnionRoomPlayer_DummyRfu sAcceptedActivityIds_SingleBattle sAcceptedActivityIds_DoubleBattle sAcceptedActivityIds_MultiBattle sAcceptedActivityIds_Trade sAcceptedActivityIds_PokemonJump sAcceptedActivityIds_BerryCrush sAcceptedActivityIds_BerryPicking sAcceptedActivityIds_WonderCard sAcceptedActivityIds_WonderNews sAcceptedActivityIds_Resume sAcceptedActivityIds_Init sAcceptedActivityIds_Unk11 sAcceptedActivityIds_RecordCorner sAcceptedActivityIds_BerryBlender sAcceptedActivityIds_CoolContest sAcceptedActivityIds_BeautyContest sAcceptedActivityIds_CuteContest sAcceptedActivityIds_SmartContest sAcceptedActivityIds_ToughContest sAcceptedActivityIds_BattleTower sAcceptedActivityIds_BattleTowerOpen sAcceptedActivityIds sLinkGroupToURoomActivity

/// `__typeof__(sWirelessLinkMain)`
#[repr(C)]
#[derive(Clone, Copy)]
pub union sWirelessLinkMain_t {
    pub leader: crate::global::Link<WirelessLink_Leader>,
    pub group: crate::global::Link<WirelessLink_Group>,
    pub uRoom: crate::global::Link<WirelessLink_URoom>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sWirelessLinkMain_t {}

unsafe impl Sync for sWirelessLinkMain_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<sWirelessLinkMain_t>() == 4);
};

const LG_STATE_ASK_JOIN_GROUP: u8 = 5;
const LG_STATE_ASK_LEAVE_GROUP: u8 = 7;
const LG_STATE_ASK_LEAVE_GROUP_HANDLE_INPUT: u8 = 8;
const LG_STATE_CANCELED: u8 = 11;
const LG_STATE_CANCEL_CHOOSE_LEADER: u8 = 10;
const LG_STATE_CHOOSE_LEADER_HANDLE_INPUT: u8 = 3;
const LG_STATE_CHOOSE_LEADER_MSG: u8 = 1;
const LG_STATE_DISCONNECTED: u8 = 14;
const LG_STATE_INIT: u8 = 0;
const LG_STATE_INIT_WINDOWS: u8 = 2;
const LG_STATE_MAIN: u8 = 6;
const LG_STATE_READY_START_ACTIVITY: u8 = 20;
const LG_STATE_RETRY_CONNECTION: u8 = 15;
const LG_STATE_RFU_ERROR: u8 = 12;
const LG_STATE_RFU_ERROR_SHUTDOWN: u8 = 13;
const LG_STATE_SHUTDOWN: u8 = 23;
const LG_STATE_START_ACTIVITY: u8 = 21;
const LG_STATE_TRADE_NOT_READY: u8 = 18;
const LG_STATE_TRADE_NOT_READY_RETRY: u8 = 19;
const LG_STATE_WAIT_LEAVE_GROUP: u8 = 9;
const LL_STATE_ACCEPTED_FINAL_MEMBER: u8 = 13;
const LL_STATE_ACCEPT_NEW_MEMBER_PROMPT: u32 = 7;
const LL_STATE_ACCEPT_NEW_MEMBER_PROMPT_HANDLE_INPUT: u8 = 11;
const LL_STATE_AWAIT_PLAYERS: u8 = 6;
const LL_STATE_CANCEL_PROMPT: u8 = 19;
const LL_STATE_CANCEL_PROMPT_HANDLE_INPUT: u8 = 20;
const LL_STATE_CANCEL_WITH_MSG: u8 = 30;
const LL_STATE_CONFIRMED_MEMBERS: u8 = 17;
const LL_STATE_FAILED: u8 = 24;
const LL_STATE_FINAL_MEMBER_CHECK: u8 = 18;
const LL_STATE_GET_AWAITING_PLAYERS_TEXT: u8 = 4;
const LL_STATE_INIT: u8 = 0;
const LL_STATE_INIT2: u8 = 3;
const LL_STATE_MEMBERS_OK_PROMPT: u8 = 15;
const LL_STATE_MEMBERS_OK_PROMPT_HANDLE_INPUT: u8 = 16;
const LL_STATE_MEMBER_DISCONNECTED: u8 = 29;
const LL_STATE_MEMBER_LEFT: u32 = 10;
const LL_STATE_PRINT_AWAITING_PLAYERS: u8 = 5;
const LL_STATE_RETRY: u8 = 22;
const LL_STATE_SHUTDOWN_AND_FAIL: u8 = 23;
const LL_STATE_SHUTDOWN_AND_RETRY: u8 = 21;
const LL_STATE_TRY_START_ACTIVITY: u8 = 26;
const LL_STATE_UPDATE_AFTER_JOIN_REQUEST: u8 = 12;
const LL_STATE_WAIT_AND_CONFIRM_MEMBERS: u8 = 14;
const LL_STATE_WAIT_DISCONNECT_CHILD: u8 = 9;
const PLIST_CONTACTED: u8 = 4;
const PLIST_NEW_PLAYER: u8 = 1;
const PLIST_NONE: i32 = 0;
const PLIST_RECENT_UPDATE: i32 = 2;
const PLIST_UNUSED: u8 = 3;
const URTRADE_STATE_NONE: u16 = 0;
const URTRADE_STATE_OFFERING: u16 = 2;
const URTRADE_STATE_REGISTERING: u16 = 1;
const UR_COLOR_CANCEL: u8 = 4;
const UR_COLOR_DEFAULT: u8 = 0;
const UR_COLOR_GREEN: u8 = 2;
const UR_COLOR_RED: u8 = 1;
const UR_COLOR_TRADE_BOARD_OTHER: u8 = 6;
const UR_COLOR_TRADE_BOARD_SELF: u8 = 5;
const UR_COLOR_WHITE: u8 = 3;
const UR_STATE_ACCEPT_CHAT_REQUEST: u8 = 22;
const UR_STATE_CANCEL_ACTIVITY_LINK_ERROR: u32 = 30;
const UR_STATE_CANCEL_REGISTRATION: u8 = 56;
const UR_STATE_CANCEL_REGISTRATION_PROMPT: u32 = 44;
const UR_STATE_CANCEL_REQUEST_PRINT_MSG: u8 = 36;
const UR_STATE_CANCEL_REQUEST_RESTART_LINK: u32 = 37;
const UR_STATE_CHECK_SELECTING_MON: u8 = 3;
const UR_STATE_CHECK_TRADING_BOARD: u8 = 45;
const UR_STATE_COMMUNICATING_WAIT_FOR_DATA: u8 = 38;
const UR_STATE_DECLINE_ACTIVITY_REQUEST: u8 = 10;
const UR_STATE_DO_SOMETHING_PROMPT: u8 = 5;
const UR_STATE_DO_SOMETHING_PROMPT_2: u8 = 7;
const UR_STATE_HANDLE_ACTIVITY_REQUEST: u32 = 9;
const UR_STATE_HANDLE_CONTACT_DATA: u8 = 34;
const UR_STATE_HANDLE_DO_SOMETHING_PROMPT_INPUT: u32 = 6;
const UR_STATE_INIT: u8 = 0;
const UR_STATE_INIT_LINK: u8 = 2;
const UR_STATE_INIT_OBJECTS: u8 = 1;
const UR_STATE_INTERACT_WITH_ATTENDANT: u8 = 42;
const UR_STATE_INTERACT_WITH_PLAYER: u8 = 24;
const UR_STATE_MAIN: u8 = 4;
const UR_STATE_PLAYER_CONTACTED_YOU: u8 = 11;
const UR_STATE_PRINT_AND_EXIT: u8 = 26;
const UR_STATE_PRINT_CARD_INFO: u8 = 40;
const UR_STATE_PRINT_CONTACT_MSG: u8 = 33;
const UR_STATE_PRINT_MSG: u8 = 8;
const UR_STATE_PRINT_START_ACTIVITY_MSG: u8 = 13;
const UR_STATE_RECV_ACTIVITY_REQUEST: u8 = 35;
const UR_STATE_RECV_CONTACT_DATA: u8 = 12;
const UR_STATE_RECV_JOIN_CHAT_REQUEST: u32 = 19;
const UR_STATE_REGISTER_COMPLETE: u8 = 55;
const UR_STATE_REGISTER_PROMPT: u8 = 43;
const UR_STATE_REGISTER_PROMPT_HANDLE_INPUT: u8 = 47;
const UR_STATE_REGISTER_REQUEST_TYPE: u32 = 52;
const UR_STATE_REGISTER_SELECT_MON: u8 = 54;
const UR_STATE_REGISTER_SELECT_MON_FADE: u32 = 53;
const UR_STATE_REQUEST_DECLINED: u8 = 32;
const UR_STATE_SEND_ACTIVITY_REQUEST: u8 = 27;
const UR_STATE_SEND_TRADE_REQUST: u32 = 31;
const UR_STATE_START_ACTIVITY: u8 = 18;
const UR_STATE_START_ACTIVITY_FADE: u8 = 17;
const UR_STATE_START_ACTIVITY_FREE_UROOM: u8 = 16;
const UR_STATE_START_ACTIVITY_LINK: u32 = 14;
const UR_STATE_START_ACTIVITY_WAIT_FOR_LINK: u8 = 15;
const UR_STATE_TRADE_OFFER_MON: u8 = 51;
const UR_STATE_TRADE_PROMPT: u32 = 49;
const UR_STATE_TRADE_SELECT_MON: u8 = 50;
const UR_STATE_TRADING_BOARD_HANDLE_INPUT: u8 = 48;
const UR_STATE_TRADING_BOARD_LOAD: u8 = 46;
const UR_STATE_TRAINER_APPEARS_BUSY: u8 = 28;
const UR_STATE_TRY_ACCEPT_CHAT_REQUEST: u8 = 21;
const UR_STATE_TRY_ACCEPT_CHAT_REQUEST_DELAY: u8 = 20;
const UR_STATE_TRY_COMMUNICATING: u8 = 25;
const UR_STATE_WAIT_FINISH_READING_CARD: u8 = 41;
const UR_STATE_WAIT_FOR_CONTACT_DATA: u8 = 39;
const UR_STATE_WAIT_FOR_RESPONSE_TO_REQUEST: u8 = 29;
const UR_STATE_WAIT_FOR_START_MENU: u8 = 23;

static sAcceptedActivityIds: Table<CArray<crate::global::Link<u8>, 22>> =
    Table((&raw const crate::data::union_room::sAcceptedActivityIds).cast());
static sAwaitingResponseTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sAwaitingResponseTexts).cast());
static sBattleDeclinedTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sBattleDeclinedTexts).cast());
static sBattleReactionTexts: Table<CArray<CArray<crate::global::Link<u8>, 4>, 2>> =
    Table((&raw const crate::data::union_room::sBattleReactionTexts).cast());
static sCantTransmitToTrainerTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sCantTransmitToTrainerTexts).cast());
static sCardColorTexts: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::union_room::sCardColorTexts).cast());
static sChatDeclinedTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sChatDeclinedTexts).cast());
static sChatReactionTexts: Table<CArray<CArray<crate::global::Link<u8>, 4>, 2>> =
    Table((&raw const crate::data::union_room::sChatReactionTexts).cast());
static sChooseTrainerTexts: Table<CArray<crate::global::Link<u8>, 22>> =
    Table((&raw const crate::data::union_room::sChooseTrainerTexts).cast());
static sCommunicatingWaitTexts: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::union_room::sCommunicatingWaitTexts).cast());
static sDeclineChatTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sDeclineChatTexts).cast());
static sGladToMeetYouTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sGladToMeetYouTexts).cast());
static sHiDoSomethingTexts: Table<CArray<CArray<crate::global::Link<u8>, 2>, 2>> =
    Table((&raw const crate::data::union_room::sHiDoSomethingTexts).cast());
static sIfYouWantToDoSomethingTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sIfYouWantToDoSomethingTexts).cast());
static sJoinChatTexts: Table<CArray<CArray<crate::global::Link<u8>, 2>, 2>> =
    Table((&raw const crate::data::union_room::sJoinChatTexts).cast());
static sLinkDroppedTexts: Table<CArray<crate::global::Link<u8>, 10>> =
    Table((&raw const crate::data::union_room::sLinkDroppedTexts).cast());
static sLinkGroupActivityNameTexts: Table<CArray<crate::global::Link<u8>, 29>> =
    Table((&raw const crate::data::union_room::sLinkGroupActivityNameTexts).cast());
static sLinkGroupToActivityAndCapacity: Table<CArray<u32, 22>> =
    Table((&raw const crate::data::union_room::sLinkGroupToActivityAndCapacity).cast());
static sLinkGroupToURoomActivity: Table<CArray<u8, 24>> =
    Table((&raw const crate::data::union_room::sLinkGroupToURoomActivity).cast());
static sListMenuTemplate_InviteToActivity: Table<ListMenuTemplate> =
    Table((&raw const crate::data::union_room::sListMenuTemplate_InviteToActivity).cast());
static sListMenuTemplate_PossibleGroupMembers: Table<ListMenuTemplate> =
    Table((&raw const crate::data::union_room::sListMenuTemplate_PossibleGroupMembers).cast());
static sListMenuTemplate_RegisterForTrade: Table<ListMenuTemplate> =
    Table((&raw const crate::data::union_room::sListMenuTemplate_RegisterForTrade).cast());
static sListMenuTemplate_UnionRoomGroups: Table<ListMenuTemplate> =
    Table((&raw const crate::data::union_room::sListMenuTemplate_UnionRoomGroups).cast());
static sMenuTemplate_TradingBoardRequestType: Table<ListMenuTemplate> =
    Table((&raw const crate::data::union_room::sMenuTemplate_TradingBoardRequestType).cast());
static sNoWonderSharedTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sNoWonderSharedTexts).cast());
static sPlayerContactedYouTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sPlayerContactedYouTexts).cast());
static sPlayerDisconnectedTexts: Table<CArray<crate::global::Link<u8>, 10>> =
    Table((&raw const crate::data::union_room::sPlayerDisconnectedTexts).cast());
static sPlayerUnavailableTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sPlayerUnavailableTexts).cast());
static sPlayersNeededOrModeTexts: Table<CArray<CArray<crate::global::Link<u8>, 5>, 5>> =
    Table((&raw const crate::data::union_room::sPlayersNeededOrModeTexts).cast());
static sShowTrainerCardDeclinedTexts: Table<CArray<crate::global::Link<u8>, 2>> =
    Table((&raw const crate::data::union_room::sShowTrainerCardDeclinedTexts).cast());
static sStartActivityTexts: Table<CArray<CArray<CArray<crate::global::Link<u8>, 3>, 2>, 2>> =
    Table((&raw const crate::data::union_room::sStartActivityTexts).cast());
static sText_AnOKWasSentToPlayer: Table<CArray<u8, 24>> =
    Table((&raw const crate::data::union_room::sText_AnOKWasSentToPlayer).cast());
static sText_AreTheseMembersOK: Table<CArray<u8, 26>> =
    Table((&raw const crate::data::union_room::sText_AreTheseMembersOK).cast());
static sText_AskTrainerToMakeTrade: Table<CArray<u8, 42>> =
    Table((&raw const crate::data::union_room::sText_AskTrainerToMakeTrade).cast());
static sText_AwaitingCommunication: Table<CArray<u8, 48>> =
    Table((&raw const crate::data::union_room::sText_AwaitingCommunication).cast());
static sText_AwaitingLinkPressStart: Table<CArray<u8, 54>> =
    Table((&raw const crate::data::union_room::sText_AwaitingLinkPressStart).cast());
static sText_AwaitingOtherMembers: Table<CArray<u8, 28>> =
    Table((&raw const crate::data::union_room::sText_AwaitingOtherMembers).cast());
static sText_AwaitingPlayersResponse: Table<CArray<u8, 24>> =
    Table((&raw const crate::data::union_room::sText_AwaitingPlayersResponse).cast());
static sText_AwaitingPlayersResponseAboutTrade: Table<CArray<u8, 40>> =
    Table((&raw const crate::data::union_room::sText_AwaitingPlayersResponseAboutTrade).cast());
static sText_AwaitingResponseFromWirelessSystem: Table<CArray<u8, 60>> =
    Table((&raw const crate::data::union_room::sText_AwaitingResponseFromWirelessSystem).cast());
static sText_BButtonCancel: Table<CArray<u8, 9>> =
    Table((&raw const crate::data::union_room::sText_BButtonCancel).cast());
static sText_BattleChallenge: Table<CArray<u8, 82>> =
    Table((&raw const crate::data::union_room::sText_BattleChallenge).cast());
static sText_CancelModeWithTheseMembers: Table<CArray<u8, 35>> =
    Table((&raw const crate::data::union_room::sText_CancelModeWithTheseMembers).cast());
static sText_CancelRegistrationOfEgg: Table<CArray<u8, 37>> =
    Table((&raw const crate::data::union_room::sText_CancelRegistrationOfEgg).cast());
static sText_CancelRegistrationOfMon: Table<CArray<u8, 43>> =
    Table((&raw const crate::data::union_room::sText_CancelRegistrationOfMon).cast());
static sText_ChatDropped: Table<CArray<u8, 28>> =
    Table((&raw const crate::data::union_room::sText_ChatDropped).cast());
static sText_ChatEnded: Table<CArray<u8, 21>> =
    Table((&raw const crate::data::union_room::sText_ChatEnded).cast());
static sText_ChatInvitation: Table<CArray<u8, 76>> =
    Table((&raw const crate::data::union_room::sText_ChatInvitation).cast());
static sText_ChooseJoinCancel: Table<CArray<u8, 27>> =
    Table((&raw const crate::data::union_room::sText_ChooseJoinCancel).cast());
static sText_ChooseRequestedMonType: Table<CArray<u8, 69>> =
    Table((&raw const crate::data::union_room::sText_ChooseRequestedMonType).cast());
static sText_ChooseTrainer: Table<CArray<u8, 25>> =
    Table((&raw const crate::data::union_room::sText_ChooseTrainer).cast());
static sText_Colon: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::union_room::sText_Colon).cast());
static sText_DontHaveEggTrainerWants: Table<CArray<u8, 38>> =
    Table((&raw const crate::data::union_room::sText_DontHaveEggTrainerWants).cast());
static sText_DontHaveTypeTrainerWants: Table<CArray<u8, 49>> =
    Table((&raw const crate::data::union_room::sText_DontHaveTypeTrainerWants).cast());
static sText_EggTrade: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::union_room::sText_EggTrade).cast());
static sText_FinishedCheckingPlayersTrainerCard: Table<CArray<u8, 40>> =
    Table((&raw const crate::data::union_room::sText_FinishedCheckingPlayersTrainerCard).cast());
static sText_ID: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::union_room::sText_ID).cast());
static sText_LinkWithFriendDropped: Table<CArray<u8, 44>> =
    Table((&raw const crate::data::union_room::sText_LinkWithFriendDropped).cast());
static sText_ModeWithTheseMembersWillBeCanceled: Table<CArray<u8, 52>> =
    Table((&raw const crate::data::union_room::sText_ModeWithTheseMembersWillBeCanceled).cast());
static sText_NameWantedOfferLv: Table<CArray<u8, 28>> =
    Table((&raw const crate::data::union_room::sText_NameWantedOfferLv).cast());
static sText_NeedTwoMonsOfLevel30OrLower1: Table<CArray<u8, 68>> =
    Table((&raw const crate::data::union_room::sText_NeedTwoMonsOfLevel30OrLower1).cast());
static sText_NeedTwoMonsOfLevel30OrLower2: Table<CArray<u8, 59>> =
    Table((&raw const crate::data::union_room::sText_NeedTwoMonsOfLevel30OrLower2).cast());
static sText_OfferDeclined1: Table<CArray<u8, 25>> =
    Table((&raw const crate::data::union_room::sText_OfferDeclined1).cast());
static sText_OfferDeclined2: Table<CArray<u8, 25>> =
    Table((&raw const crate::data::union_room::sText_OfferDeclined2).cast());
static sText_OfferToTradeEgg: Table<CArray<u8, 82>> =
    Table((&raw const crate::data::union_room::sText_OfferToTradeEgg).cast());
static sText_OfferToTradeMon: Table<CArray<u8, 116>> =
    Table((&raw const crate::data::union_room::sText_OfferToTradeMon).cast());
static sText_PlayerContactedYouAddToMembers: Table<CArray<u8, 38>> =
    Table((&raw const crate::data::union_room::sText_PlayerContactedYouAddToMembers).cast());
static sText_PlayerContactedYouForXAccept: Table<CArray<u8, 33>> =
    Table((&raw const crate::data::union_room::sText_PlayerContactedYouForXAccept).cast());
static sText_PlayerContactedYouShareX: Table<CArray<u8, 37>> =
    Table((&raw const crate::data::union_room::sText_PlayerContactedYouShareX).cast());
static sText_PlayerHasBeenAskedToRegisterYouPleaseWait: Table<CArray<u8, 60>> = Table(
    (&raw const crate::data::union_room::sText_PlayerHasBeenAskedToRegisterYouPleaseWait).cast(),
);
static sText_PlayerOKdRegistration: Table<CArray<u8, 39>> =
    Table((&raw const crate::data::union_room::sText_PlayerOKdRegistration).cast());
static sText_PlayerSentBackOK: Table<CArray<u8, 22>> =
    Table((&raw const crate::data::union_room::sText_PlayerSentBackOK).cast());
static sText_PleaseStartOver: Table<CArray<u8, 38>> =
    Table((&raw const crate::data::union_room::sText_PleaseStartOver).cast());
static sText_QuitBeingMember: Table<CArray<u8, 21>> =
    Table((&raw const crate::data::union_room::sText_QuitBeingMember).cast());
static sText_RegisterMonAtTradingBoard: Table<CArray<u8, 137>> =
    Table((&raw const crate::data::union_room::sText_RegisterMonAtTradingBoard).cast());
static sText_RegistrationCanceled: Table<CArray<u8, 33>> =
    Table((&raw const crate::data::union_room::sText_RegistrationCanceled).cast());
static sText_RegistrationCanceled2: Table<CArray<u8, 37>> =
    Table((&raw const crate::data::union_room::sText_RegistrationCanceled2).cast());
static sText_RegistrationCompleted: Table<CArray<u8, 34>> =
    Table((&raw const crate::data::union_room::sText_RegistrationCompleted).cast());
static sText_SearchingForWirelessSystemWait: Table<CArray<u8, 55>> =
    Table((&raw const crate::data::union_room::sText_SearchingForWirelessSystemWait).cast());
static sText_ShowTrainerCard: Table<CArray<u8, 91>> =
    Table((&raw const crate::data::union_room::sText_ShowTrainerCard).cast());
static sText_TradeCanceled: Table<CArray<u8, 30>> =
    Table((&raw const crate::data::union_room::sText_TradeCanceled).cast());
static sText_TradeOfferRejected: Table<CArray<u8, 32>> =
    Table((&raw const crate::data::union_room::sText_TradeOfferRejected).cast());
static sText_TradingBoardInfo: Table<CArray<u8, 313>> =
    Table((&raw const crate::data::union_room::sText_TradingBoardInfo).cast());
static sText_TrainerAppearsBusy: Table<CArray<u8, 36>> =
    Table((&raw const crate::data::union_room::sText_TrainerAppearsBusy).cast());
static sText_TrainerBattleBusy: Table<CArray<u8, 69>> =
    Table((&raw const crate::data::union_room::sText_TrainerBattleBusy).cast());
static sText_TrainerCardInfoPage1: Table<CArray<u8, 61>> =
    Table((&raw const crate::data::union_room::sText_TrainerCardInfoPage1).cast());
static sText_TrainerCardInfoPage2: Table<CArray<u8, 56>> =
    Table((&raw const crate::data::union_room::sText_TrainerCardInfoPage2).cast());
static sText_WaitOrShowCardTexts: Table<CArray<CArray<crate::global::Link<u8>, 4>, 2>> =
    Table((&raw const crate::data::union_room::sText_WaitOrShowCardTexts).cast());
static sText_WhichMonWillYouOffer: Table<CArray<u8, 54>> =
    Table((&raw const crate::data::union_room::sText_WhichMonWillYouOffer).cast());
static sText_WirelessLinkDropped: Table<CArray<u8, 57>> =
    Table((&raw const crate::data::union_room::sText_WirelessLinkDropped).cast());
static sText_WirelessLinkEstablished: Table<CArray<u8, 61>> =
    Table((&raw const crate::data::union_room::sText_WirelessLinkEstablished).cast());
static sText_WirelessSearchCanceled: Table<CArray<u8, 60>> =
    Table((&raw const crate::data::union_room::sText_WirelessSearchCanceled).cast());
static sText_XCheckedTradingBoard: Table<CArray<u8, 31>> =
    Table((&raw const crate::data::union_room::sText_XCheckedTradingBoard).cast());
static sTradeBoardListMenuTemplate: Table<ListMenuTemplate> =
    Table((&raw const crate::data::union_room::sTradeBoardListMenuTemplate).cast());
static sTradeReactionTexts: Table<CArray<CArray<crate::global::Link<u8>, 4>, 2>> =
    Table((&raw const crate::data::union_room::sTradeReactionTexts).cast());
static sTrainerCardReactionTexts: Table<CArray<CArray<crate::global::Link<u8>, 2>, 2>> =
    Table((&raw const crate::data::union_room::sTrainerCardReactionTexts).cast());
static sUnionRoomPlayer_DummyRfu: Table<RfuPlayerData> =
    Table((&raw const crate::data::union_room::sUnionRoomPlayer_DummyRfu).cast());
static sWindowTemplate_5PlayerList: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_5PlayerList).cast());
static sWindowTemplate_BButtonCancel: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_BButtonCancel).cast());
static sWindowTemplate_GroupList: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_GroupList).cast());
static sWindowTemplate_InviteToActivity: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_InviteToActivity).cast());
static sWindowTemplate_NumPlayerMode: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_NumPlayerMode).cast());
static sWindowTemplate_PlayerList: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_PlayerList).cast());
static sWindowTemplate_PlayerNameAndId: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_PlayerNameAndId).cast());
static sWindowTemplate_RegisterForTrade: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_RegisterForTrade).cast());
static sWindowTemplate_TradingBoardHeader: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_TradingBoardHeader).cast());
static sWindowTemplate_TradingBoardMain: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_TradingBoardMain).cast());
static sWindowTemplate_TradingBoardRequestType: Table<WindowTemplate> =
    Table((&raw const crate::data::union_room::sWindowTemplate_TradingBoardRequestType).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnionRoomPlayerName: crate::global::Global<Aligned<CArray<u8, 12>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPlayerCurrActivity: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPlayerActivityGroupSize: crate::global::Global<u8> =
    crate::global::Global::new(0);
pub(crate) static sWirelessLinkMain: crate::global::Global<sWirelessLinkMain_t> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnused: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gRfuPartnerCompatibilityData: crate::global::Global<RfuGameCompatibilityData> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gUnionRoomOfferedSpecies: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gUnionRoomRequestedMonType: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnionRoomTrade: crate::global::Global<UnionRoomTrade> =
    crate::global::Global::new(zeroed());
pub(crate) static sLeader: crate::global::Slot<WirelessLink_Leader> = crate::global::Slot::new();
pub(crate) static sGroup: crate::global::Slot<WirelessLink_Group> = crate::global::Slot::new();
pub(crate) static sURoom: crate::global::Slot<WirelessLink_URoom> = crate::global::Slot::new();

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}

fn PrintNumPlayersWaitingForMsg(windowId: u8, capacityCode: u8, stringId: u8) {
    FillWindowPixelBuffer(windowId, 17);
    match (capacityCode as i32) << 8 {
        512 => {
            PrintUnionRoomText(
                windowId,
                FONT_NORMAL,
                sPlayersNeededOrModeTexts[0][stringId as i32 - 1],
                0,
                1,
                UR_COLOR_DEFAULT,
            );
        }
        1024 => {
            PrintUnionRoomText(
                windowId,
                FONT_NORMAL,
                sPlayersNeededOrModeTexts[1][stringId as i32 - 1],
                0,
                1,
                UR_COLOR_DEFAULT,
            );
        }
        9472 => {
            PrintUnionRoomText(
                windowId,
                FONT_NORMAL,
                sPlayersNeededOrModeTexts[2][stringId as i32 - 1],
                0,
                1,
                UR_COLOR_DEFAULT,
            );
        }
        13568 => {
            PrintUnionRoomText(
                windowId,
                FONT_NORMAL,
                sPlayersNeededOrModeTexts[3][stringId as i32 - 1],
                0,
                1,
                UR_COLOR_DEFAULT,
            );
        }
        9216 => {
            PrintUnionRoomText(
                windowId,
                FONT_NORMAL,
                sPlayersNeededOrModeTexts[4][stringId as i32 - 1],
                0,
                1,
                UR_COLOR_DEFAULT,
            );
        }
        _ => {}
    }
    CopyWindowToVram(windowId, COPYWIN_GFX);
}
fn PrintPlayerNameAndIdOnWindow(windowId: u8) {
    let mut text: CArray<u8, 30> = zeroed();
    PrintUnionRoomText(
        windowId,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        0,
        1,
        UR_COLOR_DEFAULT,
    );
    let txtPtr: crate::global::Loan<'_, u8> = StringCopy(
        crate::global::Loan::items(&mut text),
        crate::global::Rom::first(&sText_ID),
    );
    ConvertIntToDecimalStringN(
        txtPtr,
        ReadAsU16(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).playerTrainerId[0]
        ))) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        5,
    );
    PrintUnionRoomText(
        windowId,
        FONT_NORMAL,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(text.as_mut_ptr())
        },
        0,
        17,
        UR_COLOR_DEFAULT,
    );
}
fn GetAwaitingCommunicationText(dst: crate::global::Loan<'_, u8>, activity: u8) {
    match activity {
        ACTIVITY_BATTLE_SINGLE
        | ACTIVITY_BATTLE_DOUBLE
        | ACTIVITY_BATTLE_MULTI
        | ACTIVITY_TRADE
        | ACTIVITY_POKEMON_JUMP
        | ACTIVITY_BERRY_CRUSH
        | ACTIVITY_BERRY_PICK
        | ACTIVITY_BATTLE_TOWER
        | ACTIVITY_BATTLE_TOWER_OPEN
        | ACTIVITY_RECORD_CORNER
        | ACTIVITY_BERRY_BLENDER
        | ACTIVITY_WONDER_CARD
        | ACTIVITY_WONDER_NEWS
        | ACTIVITY_CONTEST_COOL
        | ACTIVITY_CONTEST_BEAUTY
        | ACTIVITY_CONTEST_CUTE
        | ACTIVITY_CONTEST_SMART
        | ACTIVITY_CONTEST_TOUGH => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Rom::first(&sText_AwaitingCommunication),
            );
        }
        _ => {}
    }
}
fn IsActivityWithVariableGroupSize(activity: u32) -> u32 {
    match activity {
        9 | 10 | 11 | 15 | 16 | 23 | 24 | 25 | 26 | 27 => {
            return TRUE as u32;
        }
        _ => {
            return FALSE as u32;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn TryBecomeLinkLeader() {
    let mut data: &crate::global::Global<WirelessLink_Leader> = crate::global::nothing();
    let taskId: u8 = CreateTask(Some(Task_TryBecomeLinkLeader), 0);
    crate::gl!(
        sWirelessLinkMain.leader = {
            data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
            crate::global::Loan::to(data)
        }
    );
    sLeader.follow(crate::global::Loan::to(data));
    crate::gl!(data.state = LL_STATE_INIT);
    crate::gl!(data.textState = 0);
    gSpecialVar_Result.set(LINKUP_ONGOING);
}
pub(crate) fn Task_TryBecomeLinkLeader(taskId: u8) {
    let mut id: u32 = 0;
    let mut val: u32 = 0;
    let data: &crate::global::Global<WirelessLink_Leader> =
        crate::gl!(sWirelessLinkMain.leader).r();
    match crate::gl!(data.state) {
        LL_STATE_INIT => {
            if gSpecialVar_0x8004.get() == LINK_GROUP_BATTLE_TOWER
                && crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) == FRONTIER_LVL_OPEN
            {
                gSpecialVar_0x8004.set(gSpecialVar_0x8004.get() + (1));
            }
            gPlayerCurrActivity
                .set(sLinkGroupToActivityAndCapacity[crate::ffi::gSpecialVar_0x8004.get()] as u8);
            sPlayerActivityGroupSize.set(
                (sLinkGroupToActivityAndCapacity[crate::ffi::gSpecialVar_0x8004.get()] >> 8) as u8,
            );
            SetHostRfuGameData(gPlayerCurrActivity.get(), 0, 0);
            SetWirelessCommType1();
            OpenLink();
            InitializeRfuLinkManager_LinkLeader(sPlayerActivityGroupSize.get() as u32 & 0x0F);
            crate::gl!(data.state = LL_STATE_INIT2);
        }
        LL_STATE_INIT2 => {
            crate::gl!(data.incomingPlayerList = crate::global::Link::alloc_zeroed(112));
            crate::gl!(data.playerList = crate::global::Link::alloc_zeroed(160));
            crate::gl!(data.playerListBackup = crate::global::Link::alloc_zeroed(160));
            ClearIncomingPlayerList(crate::gl!(data.incomingPlayerList).r(), RFU_CHILD_MAX);
            ClearRfuPlayerList(
                crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
                MAX_RFU_PLAYERS as u8,
            );
            CopyHostRfuGameDataAndUsername(
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[0].rfu.data
                )),
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[0].rfu.name[0]
                )),
            );
            crate::gl!((crate::gl!(data.playerList).r()).players[0].timeoutCounter = 0);
            crate::gl!(
                (crate::gl!(data.playerList).r()).players[0]
                    .set_groupScheduledAnim(UNION_ROOM_SPAWN_IN)
            );
            crate::gl!((crate::gl!(data.playerList).r()).players[0].set_useRedText(0));
            crate::gl!((crate::gl!(data.playerList).r()).players[0].newPlayerCountdown = 0);
            crate::gl!(
                data.listenTaskId = CreateTask_ListenForCompatiblePartners(
                    crate::gl!(data.incomingPlayerList).r(),
                    0xFF
                )
            );
            crate::gl!(
                data.bButtonCancelWindowId = AddWindow(&*sWindowTemplate_BButtonCancel) as u8
            );
            match sPlayerActivityGroupSize.get() as i32 & 0x0F {
                2..=4 => {
                    crate::gl!(data.listWindowId = AddWindow(&*sWindowTemplate_PlayerList) as u8);
                }
                5 => {
                    crate::gl!(data.listWindowId = AddWindow(&*sWindowTemplate_5PlayerList) as u8);
                }
                _ => {}
            }
            crate::gl!(data.nPlayerModeWindowId = AddWindow(&*sWindowTemplate_NumPlayerMode) as u8);
            FillWindowPixelBuffer(crate::gl!(data.bButtonCancelWindowId), 34);
            PrintUnionRoomText(
                crate::gl!(data.bButtonCancelWindowId),
                FONT_SMALL,
                crate::global::Link::first(&sText_BButtonCancel),
                8,
                1,
                UR_COLOR_CANCEL,
            );
            PutWindowTilemap(crate::gl!(data.bButtonCancelWindowId));
            CopyWindowToVram(crate::gl!(data.bButtonCancelWindowId), COPYWIN_GFX);
            DrawStdWindowFrame(crate::gl!(data.listWindowId), FALSE);
            crate::gl!(gMultiuseListMenuTemplate = *sListMenuTemplate_PossibleGroupMembers);
            crate::gl!(gMultiuseListMenuTemplate.windowId = crate::gl!(data.listWindowId));
            crate::gl!(
                data.listTaskId = ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 0)
            );
            DrawStdWindowFrame(crate::gl!(data.nPlayerModeWindowId), FALSE);
            PutWindowTilemap(crate::gl!(data.nPlayerModeWindowId));
            CopyWindowToVram(crate::gl!(data.nPlayerModeWindowId), COPYWIN_GFX);
            CopyBgTilemapBufferToVram(0);
            crate::gl!(data.playerCount = 1);
            crate::gl!(data.state = LL_STATE_GET_AWAITING_PLAYERS_TEXT);
        }
        LL_STATE_GET_AWAITING_PLAYERS_TEXT => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (sLinkGroupActivityNameTexts[gPlayerCurrActivity.get()]).rom(),
            );
            if sPlayerActivityGroupSize.get() >> 4 != 0 {
                if crate::gl!(data.playerCount) as i32
                    > (sPlayerActivityGroupSize.get() >> 4) as i32 - 1
                    && sPlayerActivityGroupSize.get() as i32 & 0x0F != 0
                {
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::first(&sText_AwaitingLinkPressStart),
                    );
                } else {
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::first(&sText_AwaitingCommunication),
                    );
                }
            } else {
                GetAwaitingCommunicationText(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    gPlayerCurrActivity.get(),
                );
            }
            PrintNumPlayersWaitingForMsg(
                crate::gl!(data.nPlayerModeWindowId),
                sPlayerActivityGroupSize.get(),
                crate::gl!(data.playerCount),
            );
            crate::gl!(data.state = LL_STATE_PRINT_AWAITING_PLAYERS);
        }
        LL_STATE_PRINT_AWAITING_PLAYERS => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            ) != 0
            {
                crate::gl!(data.state = LL_STATE_AWAIT_PLAYERS);
            }
        }
        LL_STATE_AWAIT_PLAYERS => {
            Leader_SetStateIfMemberListChanged(
                data,
                LL_STATE_ACCEPT_NEW_MEMBER_PROMPT,
                LL_STATE_MEMBER_LEFT,
            );
            if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                if crate::gl!(data.playerCount) == 1 {
                    crate::gl!(data.state = LL_STATE_SHUTDOWN_AND_FAIL);
                } else if sPlayerActivityGroupSize.get() as i32 & 0xF0 != 0 {
                    crate::gl!(data.state = LL_STATE_CANCEL_WITH_MSG);
                } else {
                    crate::gl!(data.state = LL_STATE_CANCEL_PROMPT);
                }
            }
            if sPlayerActivityGroupSize.get() >> 4 != 0
                && crate::gl!(data.playerCount) as i32
                    > (sPlayerActivityGroupSize.get() >> 4) as i32 - 1
                && sPlayerActivityGroupSize.get() as i32 & 0x0F != 0
                && IsRfuCommunicatingWithAllChildren() != 0
                && crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0
            {
                crate::gl!(data.state = LL_STATE_MEMBERS_OK_PROMPT);
                LinkRfu_StopManagerAndFinalizeSlots();
            }
            if crate::gl!(data.state) == LL_STATE_AWAIT_PLAYERS
                && RfuTryDisconnectLeavingChildren() != 0
            {
                crate::gl!(data.state = LL_STATE_WAIT_DISCONNECT_CHILD);
            }
        }
        LL_STATE_WAIT_DISCONNECT_CHILD => {
            if RfuTryDisconnectLeavingChildren() == 0 {
                crate::gl!(data.state = LL_STATE_AWAIT_PLAYERS);
                crate::gl!(
                    data.playerCount = LeaderPrunePlayerList(crate::gl!(data.playerList).r())
                );
            }
        }
        10 => {
            id = (if gPlayerCurrActivity.get() as i32 & 0x0F == 2 {
                1
            } else {
                0
            }) as u32;
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                sPlayerUnavailableTexts[id],
            ) != 0
            {
                crate::gl!(
                    data.playerCount = LeaderPrunePlayerList(crate::gl!(data.playerList).r())
                );
                RedrawListMenu(crate::gl!(data.listTaskId));
                crate::gl!(data.state = LL_STATE_GET_AWAITING_PLAYERS_TEXT);
            }
        }
        LL_STATE_MEMBER_DISCONNECTED => {
            id = (if sPlayerActivityGroupSize.get() as i32 & 0x0F == 2 {
                0
            } else {
                1
            }) as u32;
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                sPlayerUnavailableTexts[id],
            ) != 0
            {
                crate::gl!(data.state = LL_STATE_SHUTDOWN_AND_RETRY);
            }
        }
        7 => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            ) != 0
            {
                crate::gl!(data.state = LL_STATE_ACCEPT_NEW_MEMBER_PROMPT_HANDLE_INPUT);
            }
        }
        LL_STATE_ACCEPT_NEW_MEMBER_PROMPT_HANDLE_INPUT => {
            match UnionRoomHandleYesNo(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                HasTrainerLeftPartnersList(
                    ReadAsU16(crate::global::Loan::to(crate::gl!(
                        &(crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                            .rfu
                            .data
                            .compatibility
                            .playerTrainerId[0]
                    ))),
                    crate::global::Loan::to(crate::gl!(
                        &(crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                            .rfu
                            .name[0]
                    )),
                ),
            ) {
                0 => {
                    LoadWirelessStatusIndicatorSpriteGfx();
                    CreateWirelessStatusIndicatorSprite(0, 0);
                    crate::gl!(data.joinRequestAnswer = RFU_STATUS_JOIN_GROUP_OK);
                    SendRfuStatusToPartner(
                        crate::gl!(data.joinRequestAnswer),
                        ReadAsU16(crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .data
                            .compatibility
                            .playerTrainerId[0]
                        ))),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .name[0]
                        )),
                    );
                    crate::gl!(data.state = LL_STATE_UPDATE_AFTER_JOIN_REQUEST);
                }
                1 | MENU_B_PRESSED => {
                    crate::gl!(data.joinRequestAnswer = RFU_STATUS_JOIN_GROUP_NO);
                    SendRfuStatusToPartner(
                        crate::gl!(data.joinRequestAnswer),
                        ReadAsU16(crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .data
                            .compatibility
                            .playerTrainerId[0]
                        ))),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .name[0]
                        )),
                    );
                    crate::gl!(data.state = LL_STATE_UPDATE_AFTER_JOIN_REQUEST);
                }
                -3 => {
                    crate::gl!(data.state = LL_STATE_WAIT_DISCONNECT_CHILD);
                }
                _ => {}
            }
        }
        LL_STATE_UPDATE_AFTER_JOIN_REQUEST => {
            val = WaitSendRfuStatusToPartner(
                ReadAsU16(crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                        .rfu
                        .data
                        .compatibility
                        .playerTrainerId[0]
                ))),
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                        .rfu
                        .name[0]
                )),
            );
            if val == 1 {
                if crate::gl!(data.joinRequestAnswer) == RFU_STATUS_JOIN_GROUP_OK {
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                            .newPlayerCountdown = 0
                    );
                    RedrawListMenu(crate::gl!(data.listTaskId));
                    crate::gl!(data.playerCount += 1);
                    if crate::gl!(data.playerCount) as i32
                        == sPlayerActivityGroupSize.get() as i32 & 0x0F
                    {
                        if sPlayerActivityGroupSize.get() as i32 & 0xF0 != 0
                            || crate::gl!(data.playerCount) == RFU_CHILD_MAX
                        {
                            crate::gl!(data.state = LL_STATE_MEMBERS_OK_PROMPT);
                        } else {
                            CopyAndTranslatePlayerName(
                                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                                crate::gl!(
                                    &(crate::gl!(data.playerList).r()).players
                                        [crate::gl!(data.playerCount) as i32 - 1]
                                ),
                            );
                            StringExpandPlaceholders(
                                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                                crate::global::Rom::first(&sText_AnOKWasSentToPlayer),
                            );
                            crate::gl!(data.state = LL_STATE_ACCEPTED_FINAL_MEMBER);
                        }
                        LinkRfu_StopManagerAndFinalizeSlots();
                        PrintNumPlayersWaitingForMsg(
                            crate::gl!(data.nPlayerModeWindowId),
                            sPlayerActivityGroupSize.get(),
                            crate::gl!(data.playerCount),
                        );
                    } else {
                        crate::gl!(data.state = LL_STATE_GET_AWAITING_PLAYERS_TEXT);
                    }
                } else {
                    RequestDisconnectSlotByTrainerNameAndId(
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .name[0]
                        )),
                        ReadAsU16(crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .data
                            .compatibility
                            .playerTrainerId[0]
                        ))),
                    );
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                            .set_groupScheduledAnim(UNION_ROOM_SPAWN_NONE)
                    );
                    LeaderPrunePlayerList(crate::gl!(data.playerList).r());
                    RedrawListMenu(crate::gl!(data.listTaskId));
                    crate::gl!(data.state = LL_STATE_GET_AWAITING_PLAYERS_TEXT);
                }
                crate::gl!(data.joinRequestAnswer = 0);
            } else if val == 2 {
                RfuSetStatus(0, 0);
                crate::gl!(data.state = LL_STATE_GET_AWAITING_PLAYERS_TEXT);
            }
        }
        LL_STATE_ACCEPTED_FINAL_MEMBER => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            ) != 0
            {
                crate::gl!(data.state = LL_STATE_WAIT_AND_CONFIRM_MEMBERS);
            }
        }
        LL_STATE_WAIT_AND_CONFIRM_MEMBERS => {
            if ({
                crate::gl!(data.delayTimerAfterOk += 1);
                crate::gl!(data.delayTimerAfterOk)
            }) > 120
            {
                crate::gl!(data.state = LL_STATE_CONFIRMED_MEMBERS);
            }
        }
        LL_STATE_MEMBERS_OK_PROMPT => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::first(&sText_AreTheseMembersOK),
            ) != 0
            {
                crate::gl!(data.state = LL_STATE_MEMBERS_OK_PROMPT_HANDLE_INPUT);
            }
        }
        LL_STATE_MEMBERS_OK_PROMPT_HANDLE_INPUT => {
            match UnionRoomHandleYesNo(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                FALSE as u32,
            ) {
                0 => {
                    crate::gl!(data.state = LL_STATE_CONFIRMED_MEMBERS);
                }
                1 | MENU_B_PRESSED => {
                    if sPlayerActivityGroupSize.get() as i32 & 0xF0 != 0 {
                        crate::gl!(data.state = LL_STATE_CANCEL_WITH_MSG);
                    } else {
                        crate::gl!(data.state = LL_STATE_CANCEL_PROMPT);
                    }
                }
                _ => {}
            }
        }
        LL_STATE_CANCEL_PROMPT => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::first(&sText_CancelModeWithTheseMembers),
            ) != 0
            {
                crate::gl!(data.state = LL_STATE_CANCEL_PROMPT_HANDLE_INPUT);
            }
        }
        LL_STATE_CANCEL_PROMPT_HANDLE_INPUT => {
            match UnionRoomHandleYesNo(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                FALSE as u32,
            ) {
                0 => {
                    crate::gl!(data.state = LL_STATE_SHUTDOWN_AND_FAIL);
                }
                1 | MENU_B_PRESSED => {
                    if sPlayerActivityGroupSize.get() as i32 & 0xF0 != 0 {
                        crate::gl!(data.state = LL_STATE_MEMBERS_OK_PROMPT);
                    } else if crate::gl!(data.playerCount) as i32
                        == sPlayerActivityGroupSize.get() as i32 & 0x0F
                    {
                        crate::gl!(data.state = LL_STATE_MEMBERS_OK_PROMPT);
                    } else {
                        crate::gl!(data.state = LL_STATE_GET_AWAITING_PLAYERS_TEXT);
                    }
                }
                _ => {}
            }
        }
        LL_STATE_CONFIRMED_MEMBERS => {
            if Leader_SetStateIfMemberListChanged(
                data,
                LL_STATE_ACCEPT_NEW_MEMBER_PROMPT,
                LL_STATE_MEMBER_DISCONNECTED as u32,
            ) == 0
            {
                crate::gl!(data.state = LL_STATE_FINAL_MEMBER_CHECK);
            }
        }
        LL_STATE_FINAL_MEMBER_CHECK => {
            if LmanAcceptSlotFlagIsNotZero() != 0 {
                if WaitRfuState(FALSE as u32) != 0 {
                    crate::gl!(data.state = LL_STATE_TRY_START_ACTIVITY);
                } else {
                    if ({
                        crate::gl!(data.memberConfirmTimeout += 1);
                        crate::gl!(data.memberConfirmTimeout)
                    }) > 300
                    {
                        crate::gl!(data.state = LL_STATE_MEMBER_DISCONNECTED);
                        crate::gl!(data.textState = 0);
                    }
                }
            } else {
                crate::gl!(data.state = LL_STATE_MEMBER_DISCONNECTED);
                crate::gl!(data.textState = 0);
            }
        }
        LL_STATE_CANCEL_WITH_MSG => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::first(&sText_ModeWithTheseMembersWillBeCanceled),
            ) != 0
            {
                crate::gl!(data.state = LL_STATE_SHUTDOWN_AND_FAIL);
            }
        }
        LL_STATE_SHUTDOWN_AND_RETRY | LL_STATE_SHUTDOWN_AND_FAIL => {
            DestroyWirelessStatusIndicatorSprite();
            LinkRfu_Shutdown();
            Leader_DestroyResources(data);
            crate::gl!(data.state += 1);
        }
        LL_STATE_FAILED => {
            ScriptContext_Enable();
            DestroyTask(taskId);
            gSpecialVar_Result.set(LINKUP_FAILED);
        }
        LL_STATE_RETRY => {
            ScriptContext_Enable();
            DestroyTask(taskId);
            gSpecialVar_Result.set(LINKUP_RETRY_ROLE_ASSIGN);
        }
        LL_STATE_TRY_START_ACTIVITY => {
            if RfuHasErrored() != 0 {
                crate::gl!(data.state = LL_STATE_MEMBER_DISCONNECTED);
            } else {
                if gReceivedRemoteLinkPlayers.get() != 0 {
                    if IsActivityWithVariableGroupSize(gPlayerCurrActivity.get() as u32) != 0 {
                        GetOtherPlayersInfoFlags();
                    }
                    UpdateGameData_GroupLockedIn(TRUE);
                    CreateTask_RunScriptAndFadeToActivity();
                    Leader_DestroyResources(data);
                    DestroyTask(taskId);
                }
            }
        }
        _ => {}
    }
}
fn Leader_DestroyResources(data: &crate::global::Global<WirelessLink_Leader>) {
    ClearWindowTilemap(crate::gl!(data.nPlayerModeWindowId));
    ClearStdWindowAndFrame(crate::gl!(data.nPlayerModeWindowId), FALSE);
    DestroyListMenuTask(
        crate::gl!(data.listTaskId),
        crate::global::Link::NULL,
        crate::global::Link::NULL,
    );
    ClearWindowTilemap(crate::gl!(data.bButtonCancelWindowId));
    ClearStdWindowAndFrame(crate::gl!(data.listWindowId), FALSE);
    CopyBgTilemapBufferToVram(0);
    RemoveWindow(crate::gl!(data.nPlayerModeWindowId));
    RemoveWindow(crate::gl!(data.listWindowId));
    RemoveWindow(crate::gl!(data.bButtonCancelWindowId));
    DestroyTask(crate::gl!(data.listenTaskId));
    Free(crate::gl!(data.playerListBackup).cast());
    Free(crate::gl!(data.playerList).cast());
    Free(crate::gl!(data.incomingPlayerList).cast());
}
fn Leader_GetAcceptNewMemberPrompt(dst: crate::global::Loan<'_, u8>, activity: u8) {
    match activity {
        ACTIVITY_BATTLE_SINGLE
        | ACTIVITY_BATTLE_DOUBLE
        | ACTIVITY_TRADE
        | ACTIVITY_BATTLE_TOWER_OPEN
        | ACTIVITY_BATTLE_TOWER => {
            StringExpandPlaceholders(
                dst,
                crate::global::Rom::first(&sText_PlayerContactedYouForXAccept),
            );
        }
        ACTIVITY_WONDER_CARD | ACTIVITY_WONDER_NEWS => {
            StringExpandPlaceholders(
                dst,
                crate::global::Rom::first(&sText_PlayerContactedYouShareX),
            );
        }
        ACTIVITY_BATTLE_MULTI
        | ACTIVITY_POKEMON_JUMP
        | ACTIVITY_BERRY_CRUSH
        | ACTIVITY_BERRY_PICK
        | ACTIVITY_RECORD_CORNER
        | ACTIVITY_BERRY_BLENDER
        | ACTIVITY_CONTEST_COOL
        | ACTIVITY_CONTEST_BEAUTY
        | ACTIVITY_CONTEST_CUTE
        | ACTIVITY_CONTEST_SMART
        | ACTIVITY_CONTEST_TOUGH => {
            StringExpandPlaceholders(
                dst,
                crate::global::Rom::first(&sText_PlayerContactedYouAddToMembers),
            );
        }
        _ => {}
    }
}
fn GetYouDeclinedTheOfferMessage(dst: crate::global::Loan<'_, u8>, activity: u8) {
    match activity {
        65 | 68 => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_OfferDeclined1));
        }
        69 | 72 => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_OfferDeclined2));
        }
        _ => {}
    }
}
fn GetYouAskedToJoinGroupPleaseWaitMessage(dst: crate::global::Loan<'_, u8>, activity: u8) {
    match activity {
        ACTIVITY_BATTLE_SINGLE
        | ACTIVITY_BATTLE_DOUBLE
        | ACTIVITY_TRADE
        | ACTIVITY_BATTLE_TOWER
        | ACTIVITY_BATTLE_TOWER_OPEN
        | ACTIVITY_WONDER_CARD
        | ACTIVITY_WONDER_NEWS => {
            StringExpandPlaceholders(
                dst,
                crate::global::Rom::first(&sText_AwaitingPlayersResponse),
            );
        }
        ACTIVITY_BATTLE_MULTI
        | ACTIVITY_POKEMON_JUMP
        | ACTIVITY_BERRY_CRUSH
        | ACTIVITY_BERRY_PICK
        | ACTIVITY_RECORD_CORNER
        | ACTIVITY_BERRY_BLENDER
        | ACTIVITY_CONTEST_COOL
        | ACTIVITY_CONTEST_BEAUTY
        | ACTIVITY_CONTEST_CUTE
        | ACTIVITY_CONTEST_SMART
        | ACTIVITY_CONTEST_TOUGH => {
            StringExpandPlaceholders(
                dst,
                crate::global::Rom::first(&sText_PlayerHasBeenAskedToRegisterYouPleaseWait),
            );
        }
        _ => {}
    }
}
fn GetGroupLeaderSentAnOKMessage(dst: crate::global::Loan<'_, u8>, activity: u8) {
    match activity {
        ACTIVITY_BATTLE_SINGLE
        | ACTIVITY_BATTLE_DOUBLE
        | ACTIVITY_TRADE
        | ACTIVITY_BATTLE_TOWER
        | ACTIVITY_BATTLE_TOWER_OPEN
        | ACTIVITY_WONDER_CARD
        | ACTIVITY_WONDER_NEWS => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_PlayerSentBackOK));
        }
        ACTIVITY_BATTLE_MULTI
        | ACTIVITY_POKEMON_JUMP
        | ACTIVITY_BERRY_CRUSH
        | ACTIVITY_BERRY_PICK
        | ACTIVITY_RECORD_CORNER
        | ACTIVITY_BERRY_BLENDER
        | ACTIVITY_CONTEST_COOL
        | ACTIVITY_CONTEST_BEAUTY
        | ACTIVITY_CONTEST_CUTE
        | ACTIVITY_CONTEST_SMART
        | ACTIVITY_CONTEST_TOUGH => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_PlayerOKdRegistration));
        }
        _ => {}
    }
}
fn Leader_SetStateIfMemberListChanged(
    data: &crate::global::Global<WirelessLink_Leader>,
    joinedState: u32,
    droppedState: u32,
) -> u8 {
    match LeaderUpdateGroupMembership(crate::gl!(data.playerList).r()) {
        UNION_ROOM_SPAWN_IN => {
            PlaySE(SE_PC_LOGIN);
            RedrawListMenu(crate::gl!(data.listTaskId));
            CopyAndTranslatePlayerName(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                ),
            );
            Leader_GetAcceptNewMemberPrompt(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                gPlayerCurrActivity.get(),
            );
            crate::gl!(data.state = joinedState as u8);
        }
        UNION_ROOM_SPAWN_OUT => {
            RfuSetStatus(0, 0);
            RedrawListMenu(crate::gl!(data.listTaskId));
            crate::gl!(data.state = droppedState as u8);
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
pub(crate) fn ItemPrintFunc_PossibleGroupMembers(windowId: u8, id: u32, y: u8) {
    let data: &crate::global::Global<WirelessLink_Leader> =
        crate::gl!(sWirelessLinkMain.leader).r();
    let mut colorIdx: u8 = UR_COLOR_DEFAULT;
    match crate::gl!((crate::gl!(data.playerList).r()).players[id].groupScheduledAnim()) {
        UNION_ROOM_SPAWN_IN => {
            if crate::gl!((crate::gl!(data.playerList).r()).players[id].newPlayerCountdown) != 0 {
                colorIdx = UR_COLOR_GREEN;
            }
        }
        UNION_ROOM_SPAWN_OUT => {
            colorIdx = UR_COLOR_RED;
        }
        _ => {}
    }
    PrintGroupCandidateOnWindow(
        windowId,
        0,
        y,
        crate::gl!(&(crate::gl!(data.playerList).r()).players[id]),
        colorIdx,
        id as u8,
    );
}
fn LeaderUpdateGroupMembership(list: &crate::global::Global<RfuPlayerList>) -> u8 {
    let data: &crate::global::Global<WirelessLink_Leader> =
        crate::gl!(sWirelessLinkMain.leader).r();
    let mut ret: u8 = UNION_ROOM_SPAWN_NONE;
    let mut id: i32 = 0;
    for i in 1..(MAX_RFU_PLAYERS as u8) {
        let var: u16 =
            crate::gl!((crate::gl!(data.playerList).r()).players[i].groupScheduledAnim()) as u16;
        if var == UNION_ROOM_SPAWN_IN as u16 {
            id = GetNewIncomingPlayerId(
                crate::gl!(&(crate::gl!(data.playerList).r()).players[i]),
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.incomingPlayerList).r()).players[0]
                )),
            ) as i32;
            if id != 0xFF {
                crate::gl!(
                    (crate::gl!(data.playerList).r()).players[i].rfu =
                        crate::gl!((crate::gl!(data.incomingPlayerList).r()).players[id].rfu)
                );
                crate::gl!((crate::gl!(data.playerList).r()).players[i].timeoutCounter = 1);
            } else {
                crate::gl!(
                    (crate::gl!(data.playerList).r()).players[i]
                        .set_groupScheduledAnim(UNION_ROOM_SPAWN_OUT)
                );
                ret = UNION_ROOM_SPAWN_OUT;
            }
        }
    }
    id = 0;
    while id < RFU_CHILD_MAX as i32 {
        TryAddIncomingPlayerToList(
            crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
            crate::gl!(&(crate::gl!(data.incomingPlayerList).r()).players[id]),
            MAX_RFU_PLAYERS as u8,
        );
        id += 1;
    }
    if ret != UNION_ROOM_SPAWN_OUT {
        for id in 0..MAX_RFU_PLAYERS {
            if crate::gl!((crate::gl!(data.playerList).r()).players[id].newPlayerCountdown) != 0 {
                ret = UNION_ROOM_SPAWN_IN;
            }
        }
    }
    ret
}
fn LeaderPrunePlayerList(list: &crate::global::Global<RfuPlayerList>) -> u8 {
    let data: &crate::global::Global<WirelessLink_Leader> =
        crate::gl!(sWirelessLinkMain.leader).r();
    for i in 0..MAX_RFU_PLAYERS {
        crate::gl!(
            (crate::gl!(data.playerListBackup).r()).players[i] =
                crate::gl!((crate::gl!(data.playerList).r()).players[i])
        );
    }
    let mut copiedCount: u8 = 0;
    let mut i: i32 = 0;
    while i < MAX_RFU_PLAYERS {
        if crate::gl!((crate::gl!(data.playerListBackup).r()).players[i].groupScheduledAnim())
            == UNION_ROOM_SPAWN_IN
        {
            crate::gl!(
                (crate::gl!(data.playerList).r()).players[copiedCount] =
                    crate::gl!((crate::gl!(data.playerListBackup).r()).players[i])
            );
            copiedCount += 1;
        }
        i += 1;
    }
    let mut playerCount: u8 = copiedCount;
    while copiedCount < MAX_RFU_PLAYERS as u8 {
        crate::gl!(
            (crate::gl!(data.playerList).r()).players[copiedCount].rfu = *sUnionRoomPlayer_DummyRfu
        );
        crate::gl!((crate::gl!(data.playerList).r()).players[copiedCount].timeoutCounter = 0);
        crate::gl!(
            (crate::gl!(data.playerList).r()).players[copiedCount]
                .set_groupScheduledAnim(UNION_ROOM_SPAWN_NONE)
        );
        crate::gl!((crate::gl!(data.playerList).r()).players[copiedCount].set_useRedText(FALSE));
        crate::gl!((crate::gl!(data.playerList).r()).players[copiedCount].newPlayerCountdown = 0);
        copiedCount += 1;
    }
    'l5: for i in 0..MAX_RFU_PLAYERS {
        'l4: {
            if crate::gl!((crate::gl!(data.playerList).r()).players[i].groupScheduledAnim())
                != UNION_ROOM_SPAWN_IN
            {
                break 'l4;
            }
            if crate::gl!((crate::gl!(data.playerList).r()).players[i].newPlayerCountdown) != 64 {
                break 'l4;
            }
            playerCount = i as u8;
            break 'l5;
        }
    }
    playerCount
}
#[unsafe(no_mangle)]
pub fn TryJoinLinkGroup() {
    let mut data: &crate::global::Global<WirelessLink_Group> = crate::global::nothing();
    let taskId: u8 = CreateTask(Some(Task_TryJoinLinkGroup), 0);
    crate::gl!(
        sWirelessLinkMain.group = {
            data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
            crate::global::Loan::to(data)
        }
    );
    sGroup.follow(crate::global::Loan::to(data));
    crate::gl!(data.state = LG_STATE_INIT);
    crate::gl!(data.textState = 0);
    gSpecialVar_Result.set(LINKUP_ONGOING);
}
pub(crate) fn Task_TryJoinLinkGroup(taskId: u8) {
    let mut id: i32 = 0;
    let data: &crate::global::Global<WirelessLink_Group> = crate::gl!(sWirelessLinkMain.group).r();
    match crate::gl!(data.state) {
        LG_STATE_INIT => {
            if gSpecialVar_0x8004.get() == LINK_GROUP_BATTLE_TOWER
                && crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) == FRONTIER_LVL_OPEN
            {
                gSpecialVar_0x8004.set(gSpecialVar_0x8004.get() + (1));
            }
            gPlayerCurrActivity
                .set(sLinkGroupToURoomActivity[crate::ffi::gSpecialVar_0x8004.get()]);
            SetHostRfuGameData(gPlayerCurrActivity.get(), 0, 0);
            SetWirelessCommType1();
            OpenLink();
            InitializeRfuLinkManager_JoinGroup();
            crate::gl!(data.incomingPlayerList = crate::global::Link::alloc_zeroed(112));
            crate::gl!(data.playerList = crate::global::Link::alloc_zeroed(512));
            crate::gl!(data.state = LG_STATE_CHOOSE_LEADER_MSG);
        }
        LG_STATE_CHOOSE_LEADER_MSG => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                sChooseTrainerTexts[crate::ffi::gSpecialVar_0x8004.get()],
            ) != 0
            {
                crate::gl!(data.state = LG_STATE_INIT_WINDOWS);
            }
        }
        LG_STATE_INIT_WINDOWS => {
            ClearIncomingPlayerList(crate::gl!(data.incomingPlayerList).r(), RFU_CHILD_MAX);
            ClearRfuPlayerList(
                crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
                MAX_RFU_PLAYER_LIST_SIZE,
            );
            crate::gl!(
                data.listenTaskId = CreateTask_ListenForCompatiblePartners(
                    crate::gl!(data.incomingPlayerList).r(),
                    gSpecialVar_0x8004.get() as u32,
                )
            );
            crate::gl!(
                data.bButtonCancelWindowId = AddWindow(&*sWindowTemplate_BButtonCancel) as u8
            );
            crate::gl!(data.listWindowId = AddWindow(&*sWindowTemplate_GroupList) as u8);
            crate::gl!(
                data.playerNameAndIdWindowId = AddWindow(&*sWindowTemplate_PlayerNameAndId) as u8
            );
            FillWindowPixelBuffer(crate::gl!(data.bButtonCancelWindowId), 34);
            PrintUnionRoomText(
                crate::gl!(data.bButtonCancelWindowId),
                FONT_SMALL,
                crate::global::Link::first(&sText_ChooseJoinCancel),
                8,
                1,
                UR_COLOR_CANCEL,
            );
            PutWindowTilemap(crate::gl!(data.bButtonCancelWindowId));
            CopyWindowToVram(crate::gl!(data.bButtonCancelWindowId), COPYWIN_GFX);
            DrawStdWindowFrame(crate::gl!(data.listWindowId), FALSE);
            crate::gl!(gMultiuseListMenuTemplate = *sListMenuTemplate_UnionRoomGroups);
            crate::gl!(gMultiuseListMenuTemplate.windowId = crate::gl!(data.listWindowId));
            crate::gl!(
                data.listTaskId = ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 0)
            );
            DrawStdWindowFrame(crate::gl!(data.playerNameAndIdWindowId), FALSE);
            PutWindowTilemap(crate::gl!(data.playerNameAndIdWindowId));
            PrintPlayerNameAndIdOnWindow(crate::gl!(data.playerNameAndIdWindowId));
            CopyWindowToVram(crate::gl!(data.playerNameAndIdWindowId), COPYWIN_GFX);
            CopyBgTilemapBufferToVram(0);
            crate::gl!(data.leaderId = 0);
            crate::gl!(data.state = LG_STATE_CHOOSE_LEADER_HANDLE_INPUT);
        }
        LG_STATE_CHOOSE_LEADER_HANDLE_INPUT => {
            id = GetNewLeaderCandidate() as i32;
            match id {
                1 => {
                    PlaySE(SE_PC_LOGIN);
                    RedrawListMenu(crate::gl!(data.listTaskId));
                }
                0 => {
                    id = ListMenu_ProcessInput(crate::gl!(data.listTaskId));
                    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 && id != LIST_NOTHING_CHOSEN
                    {
                        let activity: u32 = crate::gl!(
                            (crate::gl!(data.playerList).r()).players[id]
                                .rfu
                                .data
                                .activity()
                        ) as u32;
                        if crate::gl!(
                            (crate::gl!(data.playerList).r()).players[id].groupScheduledAnim()
                        ) == UNION_ROOM_SPAWN_IN
                            && crate::gl!(
                                (crate::gl!(data.playerList).r()).players[id]
                                    .rfu
                                    .data
                                    .startedActivity()
                            ) == 0
                        {
                            let readyStatus: u32 = IsTryingToTradeAcrossVersionTooSoon(data, id);
                            if readyStatus == UR_TRADE_READY {
                                AskToJoinRfuGroup(data, id);
                                crate::gl!(data.state = LG_STATE_ASK_JOIN_GROUP);
                                PlaySE(SE_POKENAV_ON);
                            } else {
                                StringCopy(
                                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                                    sCantTransmitToTrainerTexts[readyStatus - 1].rom(),
                                );
                                crate::gl!(data.state = LG_STATE_TRADE_NOT_READY);
                                PlaySE(SE_POKENAV_ON);
                            }
                        } else {
                            PlaySE(SE_WALL_HIT);
                        }
                    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                        crate::gl!(data.state = LG_STATE_CANCEL_CHOOSE_LEADER);
                    }
                }
                _ => {
                    RedrawListMenu(crate::gl!(data.listTaskId));
                }
            }
        }
        LG_STATE_ASK_JOIN_GROUP => {
            GetYouAskedToJoinGroupPleaseWaitMessage(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                gPlayerCurrActivity.get(),
            );
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            ) != 0
            {
                CopyAndTranslatePlayerName(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::gl!(
                        &(crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]
                    ),
                );
                crate::gl!(data.state = LG_STATE_MAIN);
            }
        }
        LG_STATE_MAIN => {
            if gReceivedRemoteLinkPlayers.get() != 0 {
                gPlayerCurrActivity.set(crate::gl!(
                    (crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]
                        .rfu
                        .data
                        .activity()
                ));
                RfuSetStatus(0, 0);
                match gPlayerCurrActivity.get() {
                    ACTIVITY_BATTLE_SINGLE
                    | ACTIVITY_BATTLE_DOUBLE
                    | ACTIVITY_BATTLE_MULTI
                    | ACTIVITY_TRADE
                    | ACTIVITY_CHAT
                    | ACTIVITY_POKEMON_JUMP
                    | ACTIVITY_BERRY_CRUSH
                    | ACTIVITY_BERRY_PICK
                    | ACTIVITY_SPIN_TRADE
                    | ACTIVITY_BATTLE_TOWER
                    | ACTIVITY_BATTLE_TOWER_OPEN
                    | ACTIVITY_RECORD_CORNER
                    | ACTIVITY_BERRY_BLENDER
                    | ACTIVITY_WONDER_CARD
                    | ACTIVITY_WONDER_NEWS
                    | ACTIVITY_CONTEST_COOL
                    | ACTIVITY_CONTEST_BEAUTY
                    | ACTIVITY_CONTEST_CUTE
                    | ACTIVITY_CONTEST_SMART
                    | ACTIVITY_CONTEST_TOUGH => {
                        crate::gl!(data.state = LG_STATE_READY_START_ACTIVITY);
                        return;
                    }
                    _ => {}
                }
            }
            match RfuGetStatus() {
                RFU_STATUS_FATAL_ERROR => {
                    crate::gl!(data.state = LG_STATE_RFU_ERROR);
                }
                RFU_STATUS_CONNECTION_ERROR | RFU_STATUS_JOIN_GROUP_NO | RFU_STATUS_LEAVE_GROUP => {
                    crate::gl!(data.state = LG_STATE_DISCONNECTED);
                }
                RFU_STATUS_JOIN_GROUP_OK => {
                    GetGroupLeaderSentAnOKMessage(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        gPlayerCurrActivity.get(),
                    );
                    if PrintOnTextbox(
                        crate::global::Loan::to(crate::gl!(&data.textState)),
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    ) != 0
                    {
                        if gPlayerCurrActivity.get() == ACTIVITY_BATTLE_TOWER
                            || gPlayerCurrActivity.get() == ACTIVITY_BATTLE_TOWER_OPEN
                        {
                            RfuSetStatus(RFU_STATUS_ACK_JOIN_GROUP, 0);
                        } else {
                            RfuSetStatus(RFU_STATUS_WAIT_ACK_JOIN_GROUP, 0);
                            StringCopy(
                                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                                (sLinkGroupActivityNameTexts[gPlayerCurrActivity.get()]).rom(),
                            );
                            StringExpandPlaceholders(
                                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                                crate::global::Rom::first(&sText_AwaitingOtherMembers),
                            );
                        }
                    }
                }
                RFU_STATUS_WAIT_ACK_JOIN_GROUP => {
                    if crate::gl!(data.delayBeforePrint) > 240 {
                        if PrintOnTextbox(
                            crate::global::Loan::to(crate::gl!(&data.textState)),
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        ) != 0
                        {
                            RfuSetStatus(RFU_STATUS_ACK_JOIN_GROUP, 0);
                            crate::gl!(data.delayBeforePrint = 0);
                        }
                    } else {
                        match gPlayerCurrActivity.get() {
                            ACTIVITY_BATTLE_SINGLE
                            | ACTIVITY_BATTLE_DOUBLE
                            | ACTIVITY_TRADE
                            | ACTIVITY_BATTLE_TOWER
                            | ACTIVITY_BATTLE_TOWER_OPEN => {}
                            _ => {
                                crate::gl!(data.delayBeforePrint += 1);
                            }
                        }
                    }
                }
                _ => {}
            }
            if RfuGetStatus() == RFU_STATUS_OK && crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                crate::gl!(data.state = LG_STATE_ASK_LEAVE_GROUP);
            }
        }
        LG_STATE_ASK_LEAVE_GROUP => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::first(&sText_QuitBeingMember),
            ) != 0
            {
                crate::gl!(data.state = LG_STATE_ASK_LEAVE_GROUP_HANDLE_INPUT);
            }
        }
        LG_STATE_ASK_LEAVE_GROUP_HANDLE_INPUT => {
            match UnionRoomHandleYesNo(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                RfuGetStatus() as u32,
            ) {
                0 => {
                    SendLeaveGroupNotice();
                    crate::gl!(data.state = LG_STATE_WAIT_LEAVE_GROUP);
                    RedrawListMenu(crate::gl!(data.listTaskId));
                }
                1 | MENU_B_PRESSED => {
                    crate::gl!(data.state = LG_STATE_ASK_JOIN_GROUP);
                    RedrawListMenu(crate::gl!(data.listTaskId));
                }
                -3 => {
                    crate::gl!(data.state = LG_STATE_MAIN);
                    RedrawListMenu(crate::gl!(data.listTaskId));
                }
                _ => {}
            }
        }
        LG_STATE_WAIT_LEAVE_GROUP => {
            if RfuGetStatus() != 0 {
                crate::gl!(data.state = LG_STATE_MAIN);
            }
        }
        LG_STATE_CANCEL_CHOOSE_LEADER
        | LG_STATE_RFU_ERROR
        | LG_STATE_DISCONNECTED
        | LG_STATE_TRADE_NOT_READY
        | LG_STATE_READY_START_ACTIVITY => {
            ClearWindowTilemap(crate::gl!(data.playerNameAndIdWindowId));
            ClearStdWindowAndFrame(crate::gl!(data.playerNameAndIdWindowId), FALSE);
            DestroyListMenuTask(
                crate::gl!(data.listTaskId),
                crate::global::Link::NULL,
                crate::global::Link::NULL,
            );
            ClearWindowTilemap(crate::gl!(data.bButtonCancelWindowId));
            ClearStdWindowAndFrame(crate::gl!(data.listWindowId), FALSE);
            CopyBgTilemapBufferToVram(0);
            RemoveWindow(crate::gl!(data.playerNameAndIdWindowId));
            RemoveWindow(crate::gl!(data.listWindowId));
            RemoveWindow(crate::gl!(data.bButtonCancelWindowId));
            DestroyTask(crate::gl!(data.listenTaskId));
            Free(crate::gl!(data.playerList).cast());
            Free(crate::gl!(data.incomingPlayerList).cast());
            crate::gl!(data.state += 1);
        }
        LG_STATE_RFU_ERROR_SHUTDOWN => {
            DestroyWirelessStatusIndicatorSprite();
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                sPlayerDisconnectedTexts[RfuGetStatus()],
            ) != 0
            {
                gSpecialVar_Result.set(LINKUP_CONNECTION_ERROR);
                crate::gl!(data.state = LG_STATE_SHUTDOWN);
            }
        }
        LG_STATE_CANCELED => {
            DestroyWirelessStatusIndicatorSprite();
            gSpecialVar_Result.set(LINKUP_FAILED);
            crate::gl!(data.state = LG_STATE_SHUTDOWN);
        }
        LG_STATE_RETRY_CONNECTION => {
            DestroyWirelessStatusIndicatorSprite();
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                sPlayerDisconnectedTexts[RfuGetStatus()],
            ) != 0
            {
                gSpecialVar_Result.set(LINKUP_RETRY_ROLE_ASSIGN);
                crate::gl!(data.state = LG_STATE_SHUTDOWN);
            }
        }
        LG_STATE_TRADE_NOT_READY_RETRY => {
            if PrintOnTextbox(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            ) != 0
            {
                gSpecialVar_Result.set(LINKUP_RETRY_ROLE_ASSIGN);
                crate::gl!(data.state = LG_STATE_SHUTDOWN);
            }
        }
        LG_STATE_SHUTDOWN => {
            DestroyTask(taskId);
            JoinGroup_EnableScriptContexts();
            LinkRfu_Shutdown();
        }
        LG_STATE_START_ACTIVITY => {
            CreateTask_RunScriptAndFadeToActivity();
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn IsTryingToTradeAcrossVersionTooSoon(
    data: &crate::global::Global<WirelessLink_Group>,
    id: i32,
) -> u32 {
    let partner: &crate::global::Global<RfuPlayer> =
        crate::gl!(&(crate::gl!(data.playerList).r()).players[id]);
    if gPlayerCurrActivity.get() == ACTIVITY_TRADE
        && crate::gl!(partner.rfu.data.compatibility.version()) != VERSION_EMERALD as u16
    {
        if crate::gl!((crate::save_blocks::save2()).specialSaveWarpFlags) as i32 & CHAMPION_SAVEWARP
            == 0
        {
            return UR_TRADE_PLAYER_NOT_READY;
        } else if crate::gl!(partner.rfu.data.compatibility.canLinkNationally()) != 0 {
            return UR_TRADE_READY;
        }
    } else {
        return UR_TRADE_READY;
    }
    UR_TRADE_PARTNER_NOT_READY
}
fn AskToJoinRfuGroup(data: &crate::global::Global<WirelessLink_Group>, id: i32) {
    crate::gl!(data.leaderId = id as u8);
    LoadWirelessStatusIndicatorSpriteGfx();
    CreateWirelessStatusIndicatorSprite(0, 0);
    RedrawListMenu(crate::gl!(data.listTaskId));
    CopyAndTranslatePlayerName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!(&(crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]),
    );
    UpdateGameData_SetActivity(
        sLinkGroupToURoomActivity[crate::ffi::gSpecialVar_0x8004.get()],
        0,
        TRUE as u32,
    );
    CreateTask_RfuReconnectWithParent(
        crate::global::Loan::to(crate::gl!(
            &(crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]
                .rfu
                .name[0]
        )),
        ReadAsU16(crate::global::Loan::to(crate::gl!(
            &(crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]
                .rfu
                .data
                .compatibility
                .playerTrainerId[0]
        ))),
    );
}
pub fn CreateTask_ListenToWireless() -> u8 {
    let mut data: &crate::global::Global<WirelessLink_Group> = crate::global::nothing();
    let taskId: u8 = CreateTask(Some(Task_ListenToWireless), 0);
    crate::gl!(
        sWirelessLinkMain.group = {
            data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
            crate::global::Loan::to(data)
        }
    );
    crate::gl!(data.state = 0);
    crate::gl!(data.textState = 0);
    sGroup.follow(crate::global::Loan::to(data));
    taskId
}
pub(crate) fn Task_ListenToWireless(taskId: u8) {
    let data: &crate::global::Global<WirelessLink_Group> = crate::gl!(sWirelessLinkMain.group).r();
    match crate::gl!(data.state) {
        0 => {
            SetHostRfuGameData(0, 0, 0);
            SetWirelessCommType1();
            OpenLink();
            InitializeRfuLinkManager_JoinGroup();
            RfuSetIgnoreError(TRUE as u32);
            crate::gl!(data.incomingPlayerList = crate::global::Link::alloc_zeroed(112));
            crate::gl!(data.playerList = crate::global::Link::alloc_zeroed(512));
            crate::gl!(data.state = 2);
        }
        2 => {
            ClearIncomingPlayerList(crate::gl!(data.incomingPlayerList).r(), RFU_CHILD_MAX);
            ClearRfuPlayerList(
                crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
                MAX_RFU_PLAYER_LIST_SIZE,
            );
            crate::gl!(
                data.listenTaskId = CreateTask_ListenForCompatiblePartners(
                    crate::gl!(data.incomingPlayerList).r(),
                    0xFF
                )
            );
            crate::gl!(data.leaderId = 0);
            crate::gl!(data.state = 3);
        }
        3 => {
            if GetNewLeaderCandidate() == 1 {
                PlaySE(SE_PC_LOGIN);
            }
            if task_get(taskId, 15) == 0xFF {
                crate::gl!(data.state = 10);
            }
        }
        10 => {
            DestroyTask(crate::gl!(data.listenTaskId));
            Free(crate::gl!(data.playerList).cast());
            Free(crate::gl!(data.incomingPlayerList).cast());
            LinkRfu_Shutdown();
            crate::gl!(data.state += 1);
        }
        11 => {
            LinkRfu_Shutdown();
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn IsPartnerActivityAcceptable(activity: u32, linkGroup: u32) -> u32 {
    if linkGroup == 0xFF {
        return TRUE as u32;
    }
    if linkGroup < 22 {
        let mut bytes: crate::global::Loan<'_, u8> = sAcceptedActivityIds[linkGroup];
        while *bytes != 0xFF {
            if *bytes as u32 == activity {
                return TRUE as u32;
            }
            bytes = bytes.at(1);
        }
    }
    FALSE as u32
}
fn GetGroupListTextColor(data: &crate::global::Global<WirelessLink_Group>, id: u32) -> u8 {
    if crate::gl!((crate::gl!(data.playerList).r()).players[id].groupScheduledAnim())
        == UNION_ROOM_SPAWN_IN
    {
        if crate::gl!(
            (crate::gl!(data.playerList).r()).players[id]
                .rfu
                .data
                .startedActivity()
        ) != 0
        {
            return UR_COLOR_WHITE;
        } else if crate::gl!((crate::gl!(data.playerList).r()).players[id].useRedText()) != 0 {
            return UR_COLOR_RED;
        } else if crate::gl!((crate::gl!(data.playerList).r()).players[id].newPlayerCountdown) != 0
        {
            return UR_COLOR_GREEN;
        }
    }
    UR_COLOR_DEFAULT
}
pub(crate) fn ListMenuItemPrintFunc_UnionRoomGroups(windowId: u8, id: u32, y: u8) {
    let data: &crate::global::Global<WirelessLink_Group> = crate::gl!(sWirelessLinkMain.group).r();
    let colorId: u8 = GetGroupListTextColor(data, id);
    PrintGroupMemberOnWindow(
        windowId,
        8,
        y,
        crate::gl!(&(crate::gl!(data.playerList).r()).players[id]),
        colorId,
        id as u8,
    );
}
fn GetNewLeaderCandidate() -> u8 {
    let data: &crate::global::Global<WirelessLink_Group> = crate::gl!(sWirelessLinkMain.group).r();
    let mut ret: u8 = 0;
    let mut id: i32 = 0;
    for i in 0..MAX_RFU_PLAYER_LIST_SIZE {
        if crate::gl!((crate::gl!(data.playerList).r()).players[i].groupScheduledAnim())
            != UNION_ROOM_SPAWN_NONE
        {
            id = GetNewIncomingPlayerId(
                crate::gl!(&(crate::gl!(data.playerList).r()).players[i]),
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.incomingPlayerList).r()).players[0]
                )),
            ) as i32;
            if id != 0xFF {
                if crate::gl!((crate::gl!(data.playerList).r()).players[i].groupScheduledAnim())
                    == UNION_ROOM_SPAWN_IN
                {
                    if ArePlayerDataDifferent(
                        crate::gl!(&(crate::gl!(data.playerList).r()).players[i].rfu),
                        crate::gl!(&(crate::gl!(data.incomingPlayerList).r()).players[id].rfu),
                    ) != 0
                    {
                        crate::gl!(
                            (crate::gl!(data.playerList).r()).players[i].rfu = crate::gl!(
                                (crate::gl!(data.incomingPlayerList).r()).players[id].rfu
                            )
                        );
                        crate::gl!(
                            (crate::gl!(data.playerList).r()).players[i].newPlayerCountdown = 64
                        );
                        ret = 1;
                    } else {
                        if crate::gl!(
                            (crate::gl!(data.playerList).r()).players[i].newPlayerCountdown
                        ) != 0
                        {
                            crate::gl!(
                                (crate::gl!(data.playerList).r()).players[i].newPlayerCountdown -=
                                    1
                            );
                            if crate::gl!(
                                (crate::gl!(data.playerList).r()).players[i].newPlayerCountdown
                            ) == 0
                            {
                                ret = 2;
                            }
                        }
                    }
                } else {
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[i]
                            .set_groupScheduledAnim(UNION_ROOM_SPAWN_IN)
                    );
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[i].newPlayerCountdown = 64
                    );
                    ret = 1;
                }
                crate::gl!((crate::gl!(data.playerList).r()).players[i].timeoutCounter = 0);
            } else {
                if crate::gl!((crate::gl!(data.playerList).r()).players[i].groupScheduledAnim())
                    != UNION_ROOM_SPAWN_OUT
                {
                    crate::gl!((crate::gl!(data.playerList).r()).players[i].timeoutCounter += 1);
                    if crate::gl!((crate::gl!(data.playerList).r()).players[i].timeoutCounter)
                        >= 300
                    {
                        crate::gl!(
                            (crate::gl!(data.playerList).r()).players[i]
                                .set_groupScheduledAnim(UNION_ROOM_SPAWN_OUT)
                        );
                        ret = 2;
                    }
                }
            }
        }
    }
    for id in 0..(RFU_CHILD_MAX as i32) {
        if TryAddIncomingPlayerToList(
            crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
            crate::gl!(&(crate::gl!(data.incomingPlayerList).r()).players[id]),
            MAX_RFU_PLAYER_LIST_SIZE,
        ) != 0xFF
        {
            ret = 1;
        }
    }
    ret
}
pub(crate) fn Task_CreateTradeMenu(taskId: u8) {
    CB2_StartCreateTradeMenu();
    DestroyTask(taskId);
}
pub fn CreateTask_CreateTradeMenu() -> u8 {
    CreateTask(Some(Task_CreateTradeMenu), 0)
}
pub(crate) fn Task_StartUnionRoomTrade(taskId: u8) {
    let monId: u32 =
        GetPartyPositionOfRegisteredMon(crate::gl!(&sUnionRoomTrade), GetMultiplayerId());
    match task_get(taskId, 0) {
        0 => {
            task_set(taskId, 0, task_get(taskId, 0) + 1);
            SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(&gPlayerParty[monId])).cast(),
                100,
            );
        }
        1 => {
            if GetBlockReceivedStatus() == 3 {
                crate::gl!(
                    gEnemyParty[0] = crate::global::Loan::to(crate::gl!(
                        &gBlockRecvBuffer[GetMultiplayerId() as i32 ^ 1][0]
                    ))
                    .cast::<Pokemon>()
                    .read()
                );
                IncrementGameStat(GAME_STAT_NUM_UNION_ROOM_BATTLES);
                ResetBlockReceivedFlags();
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        2 => {
            crate::c::copy(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mail[0]))
                    .cast::<u8>(),
                220,
            );
            if SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                220,
            ) != 0
            {
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        3 if GetBlockReceivedStatus() == 3 => {
            crate::c::copy(
                crate::global::Loan::to(crate::gl!(&gTradeMail[0])).cast::<u8>(),
                crate::global::Loan::to(crate::gl!(
                    &gBlockRecvBuffer[GetMultiplayerId() as i32 ^ 1][0]
                ))
                .cast::<u8>(),
                216,
            );
            ResetBlockReceivedFlags();
            crate::gl!(gSelectedTradeMonPositions[0] = monId as u8);
            crate::gl!(gSelectedTradeMonPositions[1] = PARTY_SIZE as u8);
            crate::gl!(gMain.savedCallback = Some(CB2_ReturnToField));
            SetMainCallback2(Some(CB2_LinkTrade));
            ResetUnionRoomTrade(crate::gl!(&sUnionRoomTrade));
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn Task_ExchangeCards(taskId: u8) {
    match task_get(taskId, 0) {
        0 => {
            if GetMultiplayerId() == 0 {
                SendBlockRequest(BLOCK_REQ_SIZE_100);
            }
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 if GetBlockReceivedStatus() == GetLinkPlayerCountAsBitFlags() => {
            let mut recvBuff: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
            let mut i: i32 = 0;
            while i < GetLinkPlayerCount() as i32 {
                recvBuff = crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[i][0]));
                CopyTrainerCardData(
                    crate::global::Loan::to(crate::gl!(&gTrainerCards[i])),
                    recvBuff.cast(),
                    crate::gl!(gLinkPlayers[i].version) as u8,
                );
                i += 1;
            }
            if GetLinkPlayerCount() == 2 {
                recvBuff = crate::global::Loan::to(crate::gl!(
                    &gBlockRecvBuffer[GetMultiplayerId() as i32 ^ 1][0]
                ));
                MysteryGift_TryEnableStatsByFlagId(unsafe {
                    /* SAFETY: a pointer the game made itself, as in C. */
                    (*(recvBuff.ptr() as *mut TrainerCard)).hasAllFrontierSymbols
                });
            } else {
                MysteryGift_DisableStats();
            }
            ResetBlockReceivedFlags();
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn CB2_ShowCard() {
    match crate::gl!(gMain.state) {
        0 => {
            CreateTask(Some(Task_ExchangeCards), 5);
            crate::gl!(gMain.state += 1);
        }
        1 if FuncIsActiveTask(Some(Task_ExchangeCards)) == 0 => {
            ShowTrainerCardInLink(GetMultiplayerId() ^ 1, Some(CB2_ReturnToField));
        }
        _ => {}
    }
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
}
#[unsafe(no_mangle)]
pub fn StartUnionRoomBattle(battleFlags: u16) {
    HealPlayerParty();
    SavePlayerParty();
    LoadPlayerBag();
    crate::gl!(gLinkPlayers[0].linkType = LINKTYPE_BATTLE as u32);
    {
        let gl_v = GetMultiplayerId() as u16;
        let gl_i0 = GetMultiplayerId();
        crate::gl!(gLinkPlayers[gl_i0].id = gl_v)
    };
    {
        let gl_v = GetMultiplayerId() as u16 ^ 1;
        let gl_i1 = GetMultiplayerId() as i32 ^ 1;
        crate::gl!(gLinkPlayers[gl_i1].id = gl_v)
    };
    crate::gl!(gMain.savedCallback = Some(CB2_ReturnFromCableClubBattle));
    gBattleTypeFlags.set(battleFlags as u32);
    PlayBattleBGM();
}
fn WarpForWirelessMinigame(linkService: u16, x: u16, y: u16) {
    VarSet(VAR_CABLE_CLUB_STATE, linkService);
    SetWarpDestination(
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
        x as i8,
        y as i8,
    );
    SetDynamicWarpWithCoords(
        0,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
        x as i8,
        y as i8,
    );
    WarpIntoMap();
}
fn WarpForCableClubActivity(mapGroup: i8, mapNum: i8, x: i32, y: i32, linkService: u16) {
    gSpecialVar_0x8004.set(linkService);
    VarSet(VAR_CABLE_CLUB_STATE, linkService);
    gFieldLinkPlayerCount.set(GetLinkPlayerCount());
    gLocalLinkPlayerId.set(GetMultiplayerId());
    SetCableClubWarp();
    SetWarpDestination(mapGroup, mapNum, WARP_ID_NONE, x as i8, y as i8);
    WarpIntoMap();
}
pub(crate) fn CB2_TransitionToCableClub() {
    match crate::gl!(gMain.state) {
        0 => {
            CreateTask(Some(Task_ExchangeCards), 5);
            crate::gl!(gMain.state += 1);
        }
        1 if FuncIsActiveTask(Some(Task_ExchangeCards)) == 0 => {
            SetMainCallback2(Some(CB2_ReturnToFieldCableClub));
        }
        _ => {}
    }
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
}
fn CreateTrainerCardInBuffer(dest: crate::global::Loan<'_, u8>, setWonderCard: u32) {
    let card: &crate::global::Global<TrainerCard> = dest.seen();
    TrainerCard_GenerateCardForLinkPlayer(crate::global::Loan::to(card));
    if setWonderCard != 0 {
        crate::gl!(card.hasAllFrontierSymbols = GetWonderCardFlagID());
    } else {
        crate::gl!(card.hasAllFrontierSymbols = 0);
    }
}
pub(crate) fn Task_StartActivity(taskId: u8) {
    MysteryGift_DisableStats();
    match gPlayerCurrActivity.get() {
        ACTIVITY_BATTLE_SINGLE
        | ACTIVITY_BATTLE_DOUBLE
        | ACTIVITY_BATTLE_MULTI
        | ACTIVITY_TRADE
        | ACTIVITY_POKEMON_JUMP
        | ACTIVITY_BERRY_CRUSH
        | ACTIVITY_BERRY_PICK
        | ACTIVITY_SPIN_TRADE
        | ACTIVITY_RECORD_CORNER => {
            SaveLinkTrainerNames();
        }
        _ => {}
    }
    match gPlayerCurrActivity.get() {
        65 | 81 => {
            CleanupOverworldWindowsAndTilemaps();
            crate::gl!(gMain.savedCallback = Some(CB2_UnionRoomBattle));
            InitChooseHalfPartyForBattle(3);
        }
        ACTIVITY_BATTLE_SINGLE => {
            CleanupOverworldWindowsAndTilemaps();
            CreateTrainerCardInBuffer(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                TRUE as u32,
            );
            HealPlayerParty();
            SavePlayerParty();
            LoadPlayerBag();
            WarpForCableClubActivity(25, 24, 6, 8, USING_SINGLE_BATTLE);
            SetMainCallback2(Some(CB2_TransitionToCableClub));
        }
        ACTIVITY_BATTLE_DOUBLE => {
            CleanupOverworldWindowsAndTilemaps();
            HealPlayerParty();
            SavePlayerParty();
            LoadPlayerBag();
            CreateTrainerCardInBuffer(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                TRUE as u32,
            );
            WarpForCableClubActivity(25, 24, 6, 8, USING_DOUBLE_BATTLE);
            SetMainCallback2(Some(CB2_TransitionToCableClub));
        }
        ACTIVITY_BATTLE_MULTI => {
            CleanupOverworldWindowsAndTilemaps();
            HealPlayerParty();
            SavePlayerParty();
            LoadPlayerBag();
            CreateTrainerCardInBuffer(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                TRUE as u32,
            );
            WarpForCableClubActivity(25, 27, 5, 8, 5);
            SetMainCallback2(Some(CB2_TransitionToCableClub));
        }
        ACTIVITY_TRADE => {
            CreateTrainerCardInBuffer(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                TRUE as u32,
            );
            CleanupOverworldWindowsAndTilemaps();
            WarpForCableClubActivity(25, 25, 5, 8, USING_TRADE_CENTER);
            SetMainCallback2(Some(CB2_TransitionToCableClub));
        }
        ACTIVITY_RECORD_CORNER => {
            CreateTrainerCardInBuffer(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                TRUE as u32,
            );
            CleanupOverworldWindowsAndTilemaps();
            WarpForCableClubActivity(25, 26, 8, 9, USING_RECORD_CORNER);
            SetMainCallback2(Some(CB2_TransitionToCableClub));
        }
        68 => {
            CleanupOverworldWindowsAndTilemaps();
            CreateTask(Some(Task_StartUnionRoomTrade), 0);
        }
        ACTIVITY_CHAT | 69 => {
            if GetMultiplayerId() == 0 {
                LinkRfu_CreateConnectionAsParent();
            } else {
                LinkRfu_StopManagerBeforeEnteringChat();
                SetHostRfuGameData(69, 0, TRUE as u32);
            }
            EnterUnionRoomChat();
        }
        ACTIVITY_CARD | 72 => {
            CreateTrainerCardInBuffer(
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                FALSE as u32,
            );
            SetMainCallback2(Some(CB2_ShowCard));
        }
        ACTIVITY_POKEMON_JUMP => {
            WarpForWirelessMinigame(USING_MINIGAME, 5, 1);
            StartPokemonJump(GetCursorSelectionMonId() as u16, Some(CB2_LoadMap));
        }
        ACTIVITY_BERRY_CRUSH => {
            WarpForWirelessMinigame(USING_BERRY_CRUSH, 9, 1);
            StartBerryCrush(Some(CB2_LoadMap));
        }
        ACTIVITY_BERRY_PICK => {
            WarpForWirelessMinigame(USING_MINIGAME, 5, 1);
            StartDodrioBerryPicking(GetCursorSelectionMonId() as u16, Some(CB2_LoadMap));
        }
        _ => {}
    }
    DestroyTask(taskId);
    gSpecialVar_Result.set(LINKUP_SUCCESS);
    if gPlayerCurrActivity.get() != 68 {
        UnlockPlayerFieldControls();
    }
}
pub(crate) fn Task_RunScriptAndFadeToActivity(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut sendBuff: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast();
    match *data {
        0 => {
            gSpecialVar_Result.set(LINKUP_SUCCESS);
            'l2: {
                let sw1: u8 = gPlayerCurrActivity.get();
                let matched = sw1 == ACTIVITY_BATTLE_TOWER
                    || sw1 == ACTIVITY_BATTLE_TOWER_OPEN
                    || sw1 == ACTIVITY_BERRY_BLENDER
                    || sw1 == ACTIVITY_CONTEST_COOL
                    || sw1 == ACTIVITY_CONTEST_BEAUTY
                    || sw1 == ACTIVITY_CONTEST_CUTE
                    || sw1 == ACTIVITY_CONTEST_SMART
                    || sw1 == ACTIVITY_CONTEST_TOUGH;
                let mut fall = false;
                if sw1 == ACTIVITY_BATTLE_TOWER || sw1 == ACTIVITY_BATTLE_TOWER_OPEN {
                    crate::gl!(gLinkPlayers[0].linkType = LINKTYPE_BATTLE as u32);
                    crate::gl!(gLinkPlayers[0].id = 0);
                    crate::gl!(gLinkPlayers[1].id = 2);
                    *sendBuff = GetMonData2(
                        {
                            let gl_i2 = crate::gl!(gSelectedOrderFromParty[0]) as i32 - 1;
                            crate::gl!(&gPlayerParty[gl_i2])
                        },
                        MON_DATA_SPECIES,
                    ) as u16;
                    *sendBuff.at(1) = GetMonData3(
                        {
                            let gl_i3 = crate::gl!(gSelectedOrderFromParty[1]) as i32 - 1;
                            crate::gl!(&gPlayerParty[gl_i3])
                        },
                        MON_DATA_SPECIES,
                        crate::global::Link::NULL,
                    ) as u16;
                    crate::gl!(gMain.savedCallback = None);
                    *data = 4;
                    SaveLinkTrainerNames();
                    ResetBlockReceivedFlags();
                    break 'l2;
                }
                if sw1 == ACTIVITY_BERRY_BLENDER
                    || sw1 == ACTIVITY_CONTEST_COOL
                    || sw1 == ACTIVITY_CONTEST_BEAUTY
                    || sw1 == ACTIVITY_CONTEST_CUTE
                    || sw1 == ACTIVITY_CONTEST_SMART
                    || sw1 == ACTIVITY_CONTEST_TOUGH
                {
                    fall = true;
                    SaveLinkTrainerNames();
                    DestroyTask(taskId);
                }
                if fall || !matched {
                    ScriptContext_Enable();
                    *data = 1;
                    break 'l2;
                }
            }
        }
        1 => {
            if ScriptContext_IsEnabled() == 0 {
                FadeScreen(FADE_TO_BLACK, 0);
                *data = 2;
            }
        }
        2 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                if gPlayerCurrActivity.get() == ACTIVITY_29 {
                    DestroyTask(taskId);
                    SetMainCallback2(Some(CB2_StartCreateTradeMenu));
                } else {
                    SetLinkStandbyCallback();
                    *data = 3;
                }
            }
        }
        3 => {
            if IsLinkTaskFinished() != 0 {
                DestroyTask(taskId);
                CreateTask_StartActivity();
            }
        }
        4 => {
            if SendBlock(
                0,
                crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                0xE,
            ) != 0
            {
                *data = 5;
            }
        }
        5 => {
            if GetBlockReceivedStatus() == 3 {
                ResetBlockReceivedFlags();
                if AreBattleTowerLinkSpeciesSame(
                    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[0][0])),
                    crate::global::Loan::to(crate::gl!(&gBlockRecvBuffer[1][0])),
                ) != 0
                {
                    gSpecialVar_Result.set(LINKUP_FAILED_BATTLE_TOWER);
                    *data = 7;
                } else {
                    *data = 6;
                }
            }
        }
        6 => {
            ScriptContext_Enable();
            DestroyTask(taskId);
        }
        7 => {
            SetCloseLinkCallback();
            *data = 8;
        }
        8 if gReceivedRemoteLinkPlayers.get() == 0 => {
            DestroyWirelessStatusIndicatorSprite();
            ScriptContext_Enable();
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn CreateTask_RunScriptAndFadeToActivity() {
    CreateTask(Some(Task_RunScriptAndFadeToActivity), 0);
}
fn CreateTask_StartActivity() {
    let taskId: u8 = CreateTask(Some(Task_StartActivity), 0);
    task_set(taskId, 0, 0);
}
pub fn CreateTask_SendMysteryGift(activity: u32) {
    let mut data: &crate::global::Global<WirelessLink_Leader> = crate::global::nothing();
    let taskId: u8 = CreateTask(Some(Task_SendMysteryGift), 0);
    crate::gl!(
        sWirelessLinkMain.leader = {
            data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
            crate::global::Loan::to(data)
        }
    );
    crate::gl!(data.state = 0);
    crate::gl!(data.textState = 0);
    crate::gl!(data.activity = activity as u8);
    gSpecialVar_Result.set(LINKUP_ONGOING);
}
pub(crate) fn Task_SendMysteryGift(taskId: u8) {
    let data: &crate::global::Global<WirelessLink_Leader> =
        crate::gl!(sWirelessLinkMain.leader).r();
    let mut winTemplate: WindowTemplate = zeroed();
    let mut val: i32 = 0;
    match crate::gl!(data.state) {
        0 => {
            gPlayerCurrActivity.set(crate::gl!(data.activity));
            sPlayerActivityGroupSize.set(2);
            SetHostRfuGameData(crate::gl!(data.activity), 0, 0);
            SetHostRfuWonderFlags(FALSE as u32, FALSE as u32);
            SetWirelessCommType1();
            OpenLink();
            InitializeRfuLinkManager_LinkLeader(2);
            crate::gl!(data.state = 1);
        }
        1 => {
            crate::gl!(data.incomingPlayerList = crate::global::Link::alloc_zeroed(112));
            crate::gl!(data.playerList = crate::global::Link::alloc_zeroed(160));
            crate::gl!(data.playerListBackup = crate::global::Link::alloc_zeroed(160));
            ClearIncomingPlayerList(crate::gl!(data.incomingPlayerList).r(), RFU_CHILD_MAX);
            ClearRfuPlayerList(
                crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
                MAX_RFU_PLAYERS as u8,
            );
            CopyHostRfuGameDataAndUsername(
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[0].rfu.data
                )),
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[0].rfu.name[0]
                )),
            );
            crate::gl!((crate::gl!(data.playerList).r()).players[0].timeoutCounter = 0);
            crate::gl!(
                (crate::gl!(data.playerList).r()).players[0]
                    .set_groupScheduledAnim(UNION_ROOM_SPAWN_IN)
            );
            crate::gl!((crate::gl!(data.playerList).r()).players[0].set_useRedText(0));
            crate::gl!((crate::gl!(data.playerList).r()).players[0].newPlayerCountdown = 0);
            crate::gl!(
                data.listenTaskId = CreateTask_ListenForCompatiblePartners(
                    crate::gl!(data.incomingPlayerList).r(),
                    0xFF
                )
            );
            winTemplate = *sWindowTemplate_PlayerList;
            winTemplate.baseBlock = GetMysteryGiftBaseBlock();
            winTemplate.paletteNum = 12;
            crate::gl!(data.listWindowId = AddWindow(&winTemplate) as u8);
            MG_DrawTextBorder(crate::gl!(data.listWindowId));
            crate::gl!(gMultiuseListMenuTemplate = *sListMenuTemplate_PossibleGroupMembers);
            crate::gl!(gMultiuseListMenuTemplate.windowId = crate::gl!(data.listWindowId));
            crate::gl!(
                data.listTaskId = ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 0)
            );
            CopyBgTilemapBufferToVram(0);
            crate::gl!(data.playerCount = 1);
            crate::gl!(data.state = 2);
        }
        2 => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (sLinkGroupActivityNameTexts[gPlayerCurrActivity.get()]).rom(),
            );
            GetAwaitingCommunicationText(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                gPlayerCurrActivity.get(),
            );
            crate::gl!(data.state = 3);
        }
        3 => {
            MG_AddMessageTextPrinter(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
            crate::gl!(data.state = 4);
        }
        4 => {
            Leader_SetStateIfMemberListChanged(data, 5, 6);
            if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                crate::gl!(data.state = 13);
                DestroyWirelessStatusIndicatorSprite();
            }
        }
        6 => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::first(&sText_LinkWithFriendDropped),
            ) != 0
            {
                crate::gl!(
                    data.playerCount = LeaderPrunePlayerList(crate::gl!(data.playerList).r())
                );
                RedrawListMenu(crate::gl!(data.listTaskId));
                crate::gl!(data.state = 2);
            }
        }
        5 => {
            crate::gl!(data.state = 7);
        }
        7 => {
            match DoMysteryGiftYesNo(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Loan::to(crate::gl!(&data.yesNoWindowId)),
                FALSE,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            ) {
                0 => {
                    LoadWirelessStatusIndicatorSpriteGfx();
                    CreateWirelessStatusIndicatorSprite(0, 0);
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                            .newPlayerCountdown = 0
                    );
                    RedrawListMenu(crate::gl!(data.listTaskId));
                    crate::gl!(data.joinRequestAnswer = RFU_STATUS_JOIN_GROUP_OK);
                    SendRfuStatusToPartner(
                        crate::gl!(data.joinRequestAnswer),
                        ReadAsU16(crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .data
                            .compatibility
                            .playerTrainerId[0]
                        ))),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .name[0]
                        )),
                    );
                    crate::gl!(data.state = 8);
                }
                1 | MENU_B_PRESSED => {
                    crate::gl!(data.joinRequestAnswer = RFU_STATUS_JOIN_GROUP_NO);
                    SendRfuStatusToPartner(
                        crate::gl!(data.joinRequestAnswer),
                        ReadAsU16(crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .data
                            .compatibility
                            .playerTrainerId[0]
                        ))),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .name[0]
                        )),
                    );
                    crate::gl!(data.state = 8);
                }
                _ => {}
            }
        }
        8 => {
            val = WaitSendRfuStatusToPartner(
                ReadAsU16(crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                        .rfu
                        .data
                        .compatibility
                        .playerTrainerId[0]
                ))),
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                        .rfu
                        .name[0]
                )),
            ) as i32;
            if val == 1 {
                if crate::gl!(data.joinRequestAnswer) == RFU_STATUS_JOIN_GROUP_OK {
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                            .newPlayerCountdown = 0
                    );
                    RedrawListMenu(crate::gl!(data.listTaskId));
                    crate::gl!(data.playerCount += 1);
                    CopyAndTranslatePlayerName(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount) as i32 - 1]
                        ),
                    );
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::first(&sText_AnOKWasSentToPlayer),
                    );
                    crate::gl!(data.state = 9);
                    LinkRfu_StopManagerAndFinalizeSlots();
                } else {
                    RequestDisconnectSlotByTrainerNameAndId(
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .name[0]
                        )),
                        ReadAsU16(crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players
                                [crate::gl!(data.playerCount)]
                            .rfu
                            .data
                            .compatibility
                            .playerTrainerId[0]
                        ))),
                    );
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[crate::gl!(data.playerCount)]
                            .set_groupScheduledAnim(UNION_ROOM_SPAWN_NONE)
                    );
                    LeaderPrunePlayerList(crate::gl!(data.playerList).r());
                    RedrawListMenu(crate::gl!(data.listTaskId));
                    crate::gl!(data.state = 2);
                }
                crate::gl!(data.joinRequestAnswer = 0);
            } else if val == 2 {
                RfuSetStatus(0, 0);
                crate::gl!(data.state = 2);
            }
        }
        9 => {
            MG_AddMessageTextPrinter(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
            crate::gl!(data.state = 10);
        }
        10 => {
            if ({
                crate::gl!(data.delayTimerAfterOk += 1);
                crate::gl!(data.delayTimerAfterOk)
            }) > 120
            {
                crate::gl!(data.state = 11);
            }
        }
        11 => {
            if Leader_SetStateIfMemberListChanged(data, 5, 6) == 0 {
                crate::gl!(data.state = 12);
            }
        }
        12 => {
            if LmanAcceptSlotFlagIsNotZero() != 0 {
                WaitRfuState(FALSE as u32);
                crate::gl!(data.state = 15);
            } else {
                crate::gl!(data.state = 6);
            }
        }
        13 => {
            DestroyWirelessStatusIndicatorSprite();
            LinkRfu_Shutdown();
            DestroyListMenuTask(
                crate::gl!(data.listTaskId),
                crate::global::Link::NULL,
                crate::global::Link::NULL,
            );
            CopyBgTilemapBufferToVram(0);
            RemoveWindow(crate::gl!(data.listWindowId));
            DestroyTask(crate::gl!(data.listenTaskId));
            Free(crate::gl!(data.playerListBackup).cast());
            Free(crate::gl!(data.playerList).cast());
            Free(crate::gl!(data.incomingPlayerList).cast());
            crate::gl!(data.state += 1);
        }
        14 => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::first(&sText_PleaseStartOver),
            ) != 0
            {
                DestroyTask(taskId);
                gSpecialVar_Result.set(LINKUP_FAILED);
            }
        }
        15 => {
            if RfuGetStatus() == RFU_STATUS_FATAL_ERROR
                || RfuGetStatus() == RFU_STATUS_CONNECTION_ERROR
            {
                crate::gl!(data.state = 13);
            } else if gReceivedRemoteLinkPlayers.get() != 0 {
                UpdateGameData_GroupLockedIn(TRUE);
                crate::gl!(data.state += 1);
            }
        }
        16 => {
            DestroyListMenuTask(
                crate::gl!(data.listTaskId),
                crate::global::Link::NULL,
                crate::global::Link::NULL,
            );
            CopyBgTilemapBufferToVram(0);
            RemoveWindow(crate::gl!(data.listWindowId));
            DestroyTask(crate::gl!(data.listenTaskId));
            Free(crate::gl!(data.playerListBackup).cast());
            Free(crate::gl!(data.playerList).cast());
            Free(crate::gl!(data.incomingPlayerList).cast());
            SetLinkStandbyCallback();
            crate::gl!(data.state += 1);
        }
        17 if IsLinkTaskFinished() != 0 => {
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub fn CreateTask_LinkMysteryGiftWithFriend(activity: u32) {
    let mut data: &crate::global::Global<WirelessLink_Group> = crate::global::nothing();
    let taskId: u8 = CreateTask(Some(Task_CardOrNewsWithFriend), 0);
    crate::gl!(
        sWirelessLinkMain.group = {
            data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
            crate::global::Loan::to(data)
        }
    );
    sGroup.follow(crate::global::Loan::to(data));
    crate::gl!(data.state = 0);
    crate::gl!(data.textState = 0);
    crate::gl!(data.isWonderNews = activity as u8 - ACTIVITY_WONDER_CARD);
    gSpecialVar_Result.set(LINKUP_ONGOING);
}
pub(crate) fn Task_CardOrNewsWithFriend(taskId: u8) {
    let mut id: i32 = 0;
    let mut listWinTemplate: WindowTemplate = zeroed();
    let mut playerNameWinTemplate: WindowTemplate = zeroed();
    let data: &crate::global::Global<WirelessLink_Group> = crate::gl!(sWirelessLinkMain.group).r();
    match crate::gl!(data.state) {
        0 => {
            SetHostRfuGameData(crate::gl!(data.isWonderNews) + ACTIVITY_WONDER_CARD, 0, 0);
            SetWirelessCommType1();
            OpenLink();
            InitializeRfuLinkManager_JoinGroup();
            crate::gl!(data.incomingPlayerList = crate::global::Link::alloc_zeroed(112));
            crate::gl!(data.playerList = crate::global::Link::alloc_zeroed(512));
            crate::gl!(data.state = 1);
        }
        1 => {
            MG_AddMessageTextPrinter(crate::global::Link::first(&sText_ChooseTrainer));
            crate::gl!(data.state = 2);
        }
        2 => {
            ClearIncomingPlayerList(crate::gl!(data.incomingPlayerList).r(), RFU_CHILD_MAX);
            ClearRfuPlayerList(
                crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
                MAX_RFU_PLAYER_LIST_SIZE,
            );
            crate::gl!(
                data.listenTaskId = CreateTask_ListenForCompatiblePartners(
                    crate::gl!(data.incomingPlayerList).r(),
                    crate::gl!(data.isWonderNews) as u32 + LINK_GROUP_WONDER_CARD,
                )
            );
            listWinTemplate = *sWindowTemplate_GroupList;
            listWinTemplate.baseBlock = GetMysteryGiftBaseBlock();
            listWinTemplate.paletteNum = 12;
            crate::gl!(data.listWindowId = AddWindow(&listWinTemplate) as u8);
            playerNameWinTemplate = *sWindowTemplate_PlayerNameAndId;
            playerNameWinTemplate.paletteNum = 12;
            crate::gl!(data.playerNameAndIdWindowId = AddWindow(&playerNameWinTemplate) as u8);
            MG_DrawTextBorder(crate::gl!(data.listWindowId));
            crate::gl!(gMultiuseListMenuTemplate = *sListMenuTemplate_UnionRoomGroups);
            crate::gl!(gMultiuseListMenuTemplate.windowId = crate::gl!(data.listWindowId));
            crate::gl!(
                data.listTaskId = ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 0)
            );
            MG_DrawTextBorder(crate::gl!(data.playerNameAndIdWindowId));
            FillWindowPixelBuffer(crate::gl!(data.playerNameAndIdWindowId), 17);
            PutWindowTilemap(crate::gl!(data.playerNameAndIdWindowId));
            PrintPlayerNameAndIdOnWindow(crate::gl!(data.playerNameAndIdWindowId));
            CopyWindowToVram(crate::gl!(data.playerNameAndIdWindowId), COPYWIN_GFX);
            CopyBgTilemapBufferToVram(0);
            crate::gl!(data.leaderId = 0);
            crate::gl!(data.state = 3);
        }
        3 => {
            id = GetNewLeaderCandidate() as i32;
            'l2: {
                let sw1: i32 = id;
                let matched = sw1 == 1 || sw1 == 0;
                let mut fall = false;
                if sw1 == 1 {
                    fall = true;
                    PlaySE(SE_PC_LOGIN);
                }
                if fall || !matched {
                    RedrawListMenu(crate::gl!(data.listTaskId));
                    break 'l2;
                }
                if sw1 == 0 {
                    id = ListMenu_ProcessInput(crate::gl!(data.listTaskId));
                    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 && id != LIST_NOTHING_CHOSEN
                    {
                        let activity: u32 = crate::gl!(
                            (crate::gl!(data.playerList).r()).players[id]
                                .rfu
                                .data
                                .activity()
                        ) as u32;
                        if crate::gl!(
                            (crate::gl!(data.playerList).r()).players[id].groupScheduledAnim()
                        ) == UNION_ROOM_SPAWN_IN
                            && crate::gl!(
                                (crate::gl!(data.playerList).r()).players[id]
                                    .rfu
                                    .data
                                    .startedActivity()
                            ) == 0
                        {
                            crate::gl!(data.leaderId = id as u8);
                            LoadWirelessStatusIndicatorSpriteGfx();
                            CreateWirelessStatusIndicatorSprite(0, 0);
                            RedrawListMenu(crate::gl!(data.listTaskId));
                            CopyAndTranslatePlayerName(
                                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                                crate::gl!(
                                    &(crate::gl!(data.playerList).r()).players
                                        [crate::gl!(data.leaderId)]
                                ),
                            );
                            CreateTask_RfuReconnectWithParent(
                                crate::global::Loan::to(crate::gl!(
                                    &(crate::gl!(data.playerList).r()).players
                                        [crate::gl!(data.leaderId)]
                                    .rfu
                                    .name[0]
                                )),
                                ReadAsU16(crate::global::Loan::to(crate::gl!(
                                    &(crate::gl!(data.playerList).r()).players
                                        [crate::gl!(data.leaderId)]
                                    .rfu
                                    .data
                                    .compatibility
                                    .playerTrainerId[0]
                                ))),
                            );
                            PlaySE(SE_POKENAV_ON);
                            crate::gl!(data.state = 4);
                        } else {
                            PlaySE(SE_WALL_HIT);
                        }
                    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                        crate::gl!(data.state = 6);
                    }
                    break 'l2;
                }
            }
        }
        4 => {
            MG_AddMessageTextPrinter(crate::global::Link::first(&sText_AwaitingPlayersResponse));
            CopyAndTranslatePlayerName(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::gl!(&(crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]),
            );
            crate::gl!(data.state = 5);
        }
        5 => {
            if gReceivedRemoteLinkPlayers.get() != 0 {
                gPlayerCurrActivity.set(crate::gl!(
                    (crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]
                        .rfu
                        .data
                        .activity()
                ));
                crate::gl!(data.state = 10);
            }
            match RfuGetStatus() {
                RFU_STATUS_FATAL_ERROR | RFU_STATUS_CONNECTION_ERROR | RFU_STATUS_JOIN_GROUP_NO => {
                    crate::gl!(data.state = 8);
                }
                RFU_STATUS_JOIN_GROUP_OK => {
                    MG_AddMessageTextPrinter(crate::global::Link::first(&sText_PlayerSentBackOK));
                    RfuSetStatus(0, 0);
                }
                _ => {}
            }
        }
        6 | 8 | 10 => {
            DestroyListMenuTask(
                crate::gl!(data.listTaskId),
                crate::global::Link::NULL,
                crate::global::Link::NULL,
            );
            CopyBgTilemapBufferToVram(0);
            RemoveWindow(crate::gl!(data.playerNameAndIdWindowId));
            RemoveWindow(crate::gl!(data.listWindowId));
            DestroyTask(crate::gl!(data.listenTaskId));
            Free(crate::gl!(data.playerList).cast());
            Free(crate::gl!(data.incomingPlayerList).cast());
            crate::gl!(data.state += 1);
        }
        9 => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                sLinkDroppedTexts[RfuGetStatus()],
            ) != 0
            {
                DestroyWirelessStatusIndicatorSprite();
                DestroyTask(taskId);
                LinkRfu_Shutdown();
                gSpecialVar_Result.set(LINKUP_FAILED);
            }
        }
        7 => {
            DestroyWirelessStatusIndicatorSprite();
            MG_AddMessageTextPrinter(crate::global::Link::first(&sText_PleaseStartOver));
            DestroyTask(taskId);
            LinkRfu_Shutdown();
            gSpecialVar_Result.set(LINKUP_FAILED);
        }
        11 => {
            crate::gl!(data.state += 1);
            SetLinkStandbyCallback();
        }
        12 if IsLinkTaskFinished() != 0 => {
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub fn CreateTask_LinkMysteryGiftOverWireless(activity: u32) {
    let mut data: &crate::global::Global<WirelessLink_Group> = crate::global::nothing();
    let taskId: u8 = CreateTask(Some(Task_CardOrNewsOverWireless), 0);
    crate::gl!(
        sWirelessLinkMain.group = {
            data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
            crate::global::Loan::to(data)
        }
    );
    sGroup.follow(crate::global::Loan::to(data));
    crate::gl!(data.state = 0);
    crate::gl!(data.textState = 0);
    crate::gl!(data.isWonderNews = activity as u8 - ACTIVITY_WONDER_CARD);
    gSpecialVar_Result.set(LINKUP_ONGOING);
}
pub(crate) fn Task_CardOrNewsOverWireless(taskId: u8) {
    let mut id: i32 = 0;
    let mut winTemplate: WindowTemplate = zeroed();
    let data: &crate::global::Global<WirelessLink_Group> = crate::gl!(sWirelessLinkMain.group).r();
    match crate::gl!(data.state) {
        0 => {
            SetHostRfuGameData(0, 0, 0);
            SetWirelessCommType1();
            OpenLink();
            InitializeRfuLinkManager_JoinGroup();
            crate::gl!(data.incomingPlayerList = crate::global::Link::alloc_zeroed(112));
            crate::gl!(data.playerList = crate::global::Link::alloc_zeroed(512));
            crate::gl!(data.state = 1);
        }
        1 => {
            MG_AddMessageTextPrinter(crate::global::Link::first(
                &sText_SearchingForWirelessSystemWait,
            ));
            crate::gl!(data.state = 2);
        }
        2 => {
            ClearIncomingPlayerList(crate::gl!(data.incomingPlayerList).r(), RFU_CHILD_MAX);
            ClearRfuPlayerList(
                crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
                MAX_RFU_PLAYER_LIST_SIZE,
            );
            crate::gl!(
                data.listenTaskId = CreateTask_ListenForWonderDistributor(
                    crate::gl!(data.incomingPlayerList).r(),
                    crate::gl!(data.isWonderNews) as u32 + LINK_GROUP_WONDER_CARD,
                )
            );
            if crate::gl!(data.showListMenu) != 0 {
                winTemplate = *sWindowTemplate_GroupList;
                winTemplate.baseBlock = GetMysteryGiftBaseBlock();
                crate::gl!(data.listWindowId = AddWindow(&winTemplate) as u8);
                MG_DrawTextBorder(crate::gl!(data.listWindowId));
                crate::gl!(gMultiuseListMenuTemplate = *sListMenuTemplate_UnionRoomGroups);
                crate::gl!(gMultiuseListMenuTemplate.windowId = crate::gl!(data.listWindowId));
                crate::gl!(
                    data.listTaskId = ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 0)
                );
                CopyBgTilemapBufferToVram(0);
            }
            crate::gl!(data.leaderId = 0);
            crate::gl!(data.state = 3);
        }
        3 => {
            id = GetNewLeaderCandidate() as i32;
            'l2: {
                let sw1: i32 = id;
                let matched = sw1 == 1 || sw1 == 0;
                let mut fall = false;
                if sw1 == 1 {
                    fall = true;
                    PlaySE(SE_PC_LOGIN);
                }
                if fall || !matched {
                    if crate::gl!(data.showListMenu) != 0 {
                        RedrawListMenu(crate::gl!(data.listTaskId));
                    }
                    break 'l2;
                }
                if sw1 == 0 {
                    if crate::gl!(data.showListMenu) != 0 {
                        id = ListMenu_ProcessInput(crate::gl!(data.listTaskId));
                    }
                    if crate::gl!(data.refreshTimer) > 120 {
                        if crate::gl!(
                            (crate::gl!(data.playerList).r()).players[0].groupScheduledAnim()
                        ) == UNION_ROOM_SPAWN_IN
                            && crate::gl!(
                                (crate::gl!(data.playerList).r()).players[0]
                                    .rfu
                                    .data
                                    .startedActivity()
                            ) == 0
                        {
                            if HasWonderCardOrNewsByLinkGroup(
                                crate::gl!(&(crate::gl!(data.playerList).r()).players[0].rfu.data),
                                crate::gl!(data.isWonderNews) as i16
                                    + LINK_GROUP_WONDER_CARD as i16,
                            ) != 0
                            {
                                crate::gl!(data.leaderId = 0);
                                crate::gl!(data.refreshTimer = 0);
                                LoadWirelessStatusIndicatorSpriteGfx();
                                CreateWirelessStatusIndicatorSprite(0, 0);
                                CreateTask_RfuReconnectWithParent(
                                    crate::global::Loan::to(crate::gl!(
                                        &(crate::gl!(data.playerList).r()).players[0].rfu.name[0]
                                    )),
                                    ReadAsU16(crate::global::Loan::to(crate::gl!(
                                        &(crate::gl!(data.playerList).r()).players[0]
                                            .rfu
                                            .data
                                            .compatibility
                                            .playerTrainerId[0]
                                    ))),
                                );
                                PlaySE(SE_POKENAV_ON);
                                crate::gl!(data.state = 4);
                            } else {
                                PlaySE(SE_BOO);
                                crate::gl!(data.state = 10);
                            }
                        }
                    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                        crate::gl!(data.state = 6);
                        crate::gl!(data.refreshTimer = 0);
                    }
                    crate::gl!(data.refreshTimer += 1);
                    break 'l2;
                }
            }
        }
        4 => {
            MG_AddMessageTextPrinter(crate::global::Link::first(
                &sText_AwaitingResponseFromWirelessSystem,
            ));
            CopyAndTranslatePlayerName(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::gl!(&(crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]),
            );
            crate::gl!(data.state = 5);
        }
        5 => {
            if gReceivedRemoteLinkPlayers.get() != 0 {
                gPlayerCurrActivity.set(crate::gl!(
                    (crate::gl!(data.playerList).r()).players[crate::gl!(data.leaderId)]
                        .rfu
                        .data
                        .activity()
                ));
                crate::gl!(data.state = 12);
            }
            match RfuGetStatus() {
                RFU_STATUS_FATAL_ERROR | RFU_STATUS_CONNECTION_ERROR | RFU_STATUS_JOIN_GROUP_NO => {
                    crate::gl!(data.state = 8);
                }
                RFU_STATUS_JOIN_GROUP_OK => {
                    MG_AddMessageTextPrinter(crate::global::Link::first(
                        &sText_WirelessLinkEstablished,
                    ));
                    RfuSetStatus(0, 0);
                }
                _ => {}
            }
        }
        6 | 8 | 10 | 12 => {
            if crate::gl!(data.showListMenu) != 0 {
                DestroyListMenuTask(
                    crate::gl!(data.listTaskId),
                    crate::global::Link::NULL,
                    crate::global::Link::NULL,
                );
                CopyBgTilemapBufferToVram(0);
                RemoveWindow(crate::gl!(data.listWindowId));
            }
            DestroyTask(crate::gl!(data.listenTaskId));
            Free(crate::gl!(data.playerList).cast());
            Free(crate::gl!(data.incomingPlayerList).cast());
            crate::gl!(data.state += 1);
        }
        9 => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::first(&sText_WirelessLinkDropped),
            ) != 0
            {
                DestroyWirelessStatusIndicatorSprite();
                DestroyTask(taskId);
                LinkRfu_Shutdown();
                gSpecialVar_Result.set(LINKUP_FAILED);
            }
        }
        7 => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                crate::global::Link::first(&sText_WirelessSearchCanceled),
            ) != 0
            {
                DestroyWirelessStatusIndicatorSprite();
                DestroyTask(taskId);
                LinkRfu_Shutdown();
                gSpecialVar_Result.set(LINKUP_FAILED);
            }
        }
        11 => {
            if PrintMysteryGiftMenuMessage(
                crate::global::Loan::to(crate::gl!(&data.textState)),
                sNoWonderSharedTexts[crate::gl!(data.isWonderNews)],
            ) != 0
            {
                DestroyWirelessStatusIndicatorSprite();
                DestroyTask(taskId);
                LinkRfu_Shutdown();
                gSpecialVar_Result.set(LINKUP_FAILED);
            }
        }
        13 => {
            crate::gl!(data.state += 1);
            SetLinkStandbyCallback();
        }
        14 if IsLinkTaskFinished() != 0 => {
            DestroyTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn RunUnionRoom() {
    ResetHostRfuGameData();
    CreateTask(Some(Task_RunUnionRoom), 10);
    crate::gl!(sWirelessLinkMain.uRoom = crate::gl!(sWirelessLinkMain.uRoom));
    let uroom: &crate::global::Global<WirelessLink_URoom> = AllocZeroed(620).seen();
    crate::gl!(sWirelessLinkMain.uRoom = crate::global::Loan::to(uroom));
    sURoom.follow(crate::global::Loan::to(uroom));
    crate::gl!(uroom.state = UR_STATE_INIT);
    crate::gl!(uroom.textState = 0);
    crate::gl!(uroom.unknown = 0);
    crate::gl!(uroom.unreadPlayerId = 0);
    gSpecialVar_Result.set(0);
    ListMenuLoadStdPalAt(208, 1);
}
fn ReadAsU16(ptr: crate::global::Loan<'_, u8>) -> u16 {
    (*ptr.at(1) as u16) << 8 | *ptr as u16
}
fn ScheduleFieldMessageWithFollowupState(nextState: u32, src: crate::global::Loan<'_, u8>) {
    let uroom: &crate::global::Global<WirelessLink_URoom> = crate::gl!(sWirelessLinkMain.uRoom).r();
    crate::gl!(uroom.state = UR_STATE_PRINT_MSG);
    crate::gl!(uroom.stateAfterPrint = nextState as u8);
    if src != crate::global::Loan::to(crate::gl!(&gStringVar4[0])) {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            src.rom(),
        );
    }
}
fn ScheduleFieldMessageAndExit(src: crate::global::Loan<'_, u8>) {
    let uroom: &crate::global::Global<WirelessLink_URoom> = crate::gl!(sWirelessLinkMain.uRoom).r();
    crate::gl!(uroom.state = UR_STATE_PRINT_AND_EXIT);
    if src != crate::global::Loan::to(crate::gl!(&gStringVar4[0])) {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            src.rom(),
        );
    }
}
fn CopyPlayerListToBuffer(uroom: &crate::global::Global<WirelessLink_URoom>) {
    memcpy(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[16128])).cast(),
        crate::gl!(uroom.playerList).cast(),
        256,
    );
}
fn CopyPlayerListFromBuffer(uroom: &crate::global::Global<WirelessLink_URoom>) {
    memcpy(
        crate::gl!(uroom.playerList).cast(),
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[16128])).cast(),
        256,
    );
}
pub(crate) fn Task_RunUnionRoom(taskId: u8) {
    let mut id: u32 = 0;
    let mut input: i32 = 0;
    let mut playerGender: i32 = MALE as i32;
    let uroom: &crate::global::Global<WirelessLink_URoom> = crate::gl!(sWirelessLinkMain.uRoom).r();
    let mut taskData: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    'l1: {
        match crate::gl!(uroom.state) {
            UR_STATE_INIT => {
                crate::gl!(uroom.incomingChildList = crate::global::Link::alloc_zeroed(112));
                crate::gl!(uroom.incomingParentList = crate::global::Link::alloc_zeroed(112));
                crate::gl!(uroom.playerList = crate::global::Link::alloc_zeroed(256));
                crate::gl!(uroom.spawnPlayer = crate::global::Link::alloc_zeroed(32));
                ClearRfuPlayerList(
                    crate::global::Loan::to(crate::gl!(
                        &(crate::gl!(uroom.playerList).r()).players[0]
                    )),
                    MAX_UNION_ROOM_LEADERS as u8,
                );
                gPlayerCurrActivity.set(IN_UNION_ROOM);
                crate::gl!(
                    uroom.searchTaskId = CreateTask_SearchForChildOrParent(
                        crate::gl!(uroom.incomingParentList).r(),
                        crate::gl!(uroom.incomingChildList).r(),
                        LINK_GROUP_UNION_ROOM_RESUME,
                    )
                );
                InitUnionRoomPlayerObjects(crate::global::Loan::to(crate::gl!(&uroom.objects[0])));
                SetTilesAroundUnionRoomPlayersPassable();
                crate::gl!(uroom.state = UR_STATE_INIT_OBJECTS);
            }
            UR_STATE_INIT_OBJECTS => {
                CreateUnionRoomPlayerSprites(
                    crate::global::Loan::to(crate::gl!(&uroom.spriteIds[0])),
                    *taskData as i32,
                );
                if ({
                    *taskData += 1;
                    *taskData
                }) == MAX_UNION_ROOM_LEADERS as i16
                {
                    crate::gl!(uroom.state = UR_STATE_INIT_LINK);
                }
            }
            UR_STATE_INIT_LINK => {
                SetHostRfuGameData(IN_UNION_ROOM, 0, 0);
                SetTradeBoardRegisteredMonInfo(
                    crate::gl!(sUnionRoomTrade.r#type) as u32,
                    crate::gl!(sUnionRoomTrade.playerSpecies) as u32,
                    crate::gl!(sUnionRoomTrade.playerLevel) as u32,
                );
                SetWirelessCommType1();
                OpenLink();
                InitializeRfuLinkManager_EnterUnionRoom();
                ClearRfuPlayerList(
                    crate::global::Loan::to(crate::gl!(
                        &(crate::gl!(uroom.spawnPlayer).r()).players[0]
                    )),
                    1,
                );
                ClearIncomingPlayerList(crate::gl!(uroom.incomingChildList).r(), RFU_CHILD_MAX);
                ClearIncomingPlayerList(crate::gl!(uroom.incomingParentList).r(), RFU_CHILD_MAX);
                gSpecialVar_Result.set(0);
                crate::gl!(uroom.state = UR_STATE_CHECK_SELECTING_MON);
            }
            UR_STATE_CHECK_SELECTING_MON => {
                if (GetPartyMenuType() == PARTY_MENU_TYPE_UNION_ROOM_REGISTER
                    || GetPartyMenuType() == PARTY_MENU_TYPE_UNION_ROOM_TRADE)
                    && crate::gl!(sUnionRoomTrade.state) != URTRADE_STATE_NONE
                {
                    id = GetCursorSelectionMonId() as u32;
                    match crate::gl!(sUnionRoomTrade.state) {
                        URTRADE_STATE_REGISTERING => {
                            UpdateGameData_SetActivity(84, 0, TRUE as u32);
                            if id >= PARTY_SIZE as u32 {
                                ResetUnionRoomTrade(crate::gl!(&sUnionRoomTrade));
                                SetTradeBoardRegisteredMonInfo(0, 0, 0);
                                ScheduleFieldMessageAndExit(crate::global::Link::first(
                                    &sText_RegistrationCanceled,
                                ));
                            } else if RegisterTradeMonAndGetIsEgg(
                                GetCursorSelectionMonId() as u32,
                                crate::gl!(&sUnionRoomTrade),
                            ) == 0
                            {
                                ScheduleFieldMessageWithFollowupState(
                                    UR_STATE_REGISTER_REQUEST_TYPE,
                                    crate::global::Link::first(&sText_ChooseRequestedMonType),
                                );
                            } else {
                                crate::gl!(uroom.state = UR_STATE_REGISTER_COMPLETE);
                            }
                        }
                        URTRADE_STATE_OFFERING => {
                            CopyPlayerListFromBuffer(uroom);
                            *taskData.at(1) = crate::gl!(sUnionRoomTrade.offerPlayerId) as i16;
                            if id >= PARTY_SIZE as u32 {
                                ScheduleFieldMessageAndExit(crate::global::Link::first(
                                    &sText_TradeCanceled,
                                ));
                            } else {
                                UpdateGameData_SetActivity(84, 0, TRUE as u32);
                                gPlayerCurrActivity.set(68);
                                RegisterTradeMon(
                                    GetCursorSelectionMonId() as u32,
                                    crate::gl!(&sUnionRoomTrade),
                                );
                                crate::gl!(uroom.state = UR_STATE_TRADE_OFFER_MON);
                            }
                        }
                        _ => {}
                    }
                    crate::gl!(sUnionRoomTrade.state = URTRADE_STATE_NONE);
                } else {
                    crate::gl!(uroom.state = UR_STATE_MAIN);
                }
            }
            UR_STATE_MAIN => {
                if gSpecialVar_Result.get() != 0 {
                    if gSpecialVar_Result.get() == UR_INTERACT_ATTENDANT {
                        UpdateGameData_SetActivity(84, 0, TRUE as u32);
                        PlaySE(SE_PC_LOGIN);
                        StringCopy(
                            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                            crate::global::View::of_cell(crate::gl!(
                                &(crate::save_blocks::save2()).playerName[0]
                            )),
                        );
                        crate::gl!(uroom.state = UR_STATE_INTERACT_WITH_ATTENDANT);
                        gSpecialVar_Result.set(0);
                    } else if gSpecialVar_Result.get() == UR_INTERACT_START_MENU {
                        UpdateGameData_SetActivity(84, 0, TRUE as u32);
                        crate::gl!(uroom.state = UR_STATE_WAIT_FOR_START_MENU);
                        gSpecialVar_Result.set(0);
                    } else {
                        *taskData = 0;
                        *taskData.at(1) = gSpecialVar_Result.get() as i16 - 1;
                        crate::gl!(uroom.state = UR_STATE_INTERACT_WITH_PLAYER);
                        gSpecialVar_Result.set(0);
                    }
                } else if ArePlayerFieldControlsLocked() != TRUE {
                    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                        if TryInteractWithUnionRoomMember(
                            crate::gl!(uroom.playerList).r(),
                            taskData,
                            taskData.at(1),
                            crate::global::Loan::to(crate::gl!(&uroom.spriteIds[0])),
                        ) != 0
                        {
                            PlaySE(SE_SELECT);
                            StartScriptInteraction();
                            crate::gl!(uroom.state = UR_STATE_INTERACT_WITH_PLAYER);
                            break 'l1;
                        } else if IsPlayerFacingTradingBoard() != 0 {
                            UpdateGameData_SetActivity(84, 0, TRUE as u32);
                            PlaySE(SE_PC_LOGIN);
                            StartScriptInteraction();
                            StringCopy(
                                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                                crate::global::View::of_cell(crate::gl!(
                                    &(crate::save_blocks::save2()).playerName[0]
                                )),
                            );
                            crate::gl!(uroom.state = UR_STATE_CHECK_TRADING_BOARD);
                            break 'l1;
                        }
                    }
                    'l3: {
                        let sw2: u8 = HandlePlayerListUpdate();
                        let mut fall = false;
                        if sw2 == PLIST_NEW_PLAYER {
                            fall = true;
                            PlaySE(SE_PC_LOGIN);
                        }
                        if fall || sw2 == 2 {
                            ScheduleUnionRoomPlayerRefresh(uroom);
                            break 'l3;
                        }
                        if sw2 == PLIST_CONTACTED {
                            crate::gl!(uroom.state = UR_STATE_PLAYER_CONTACTED_YOU);
                            StartScriptInteraction();
                            SetTradeBoardRegisteredMonInfo(0, 0, 0);
                            UpdateGameData_SetActivity(
                                83,
                                GetActivePartnersInfo(uroom) as u32,
                                FALSE as u32,
                            );
                            break 'l3;
                        }
                    }
                    HandleUnionRoomPlayerRefresh(uroom);
                }
            }
            UR_STATE_WAIT_FOR_START_MENU => {
                if FuncIsActiveTask(Some(Task_ShowStartMenu)) == 0 {
                    UpdateGameData_SetActivity(IN_UNION_ROOM, 0, 0);
                    crate::gl!(uroom.state = UR_STATE_MAIN);
                }
            }
            UR_STATE_INTERACT_WITH_PLAYER => {
                UR_RunTextPrinters();
                playerGender = GetUnionRoomPlayerGender(
                    *taskData.at(1) as i32,
                    crate::gl!(uroom.playerList).r(),
                );
                UpdateGameData_SetActivity(84, 0, TRUE as u32);
                match UnionRoomGetPlayerInteractionResponse(
                    crate::gl!(uroom.playerList).r(),
                    *taskData as u8,
                    *taskData.at(1) as u8,
                    playerGender as u32,
                ) {
                    0 => {
                        crate::gl!(uroom.state = UR_STATE_PRINT_AND_EXIT);
                    }
                    1 => {
                        TryConnectToUnionRoomParent(
                            crate::global::Loan::to(crate::gl!(
                                &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                                    .rfu
                                    .name[0]
                            )),
                            crate::global::Loan::to(crate::gl!(
                                &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                                    .rfu
                                    .data
                            )),
                            gPlayerCurrActivity.get(),
                        );
                        crate::gl!(uroom.unreadPlayerId = id as u16);
                        crate::gl!(uroom.state = UR_STATE_TRY_COMMUNICATING);
                    }
                    2 => {
                        ScheduleFieldMessageWithFollowupState(
                            UR_STATE_RECV_JOIN_CHAT_REQUEST,
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        );
                    }
                    _ => {}
                }
            }
            UR_STATE_TRY_COMMUNICATING => {
                UR_RunTextPrinters();
                match RfuGetStatus() {
                    RFU_STATUS_NEW_CHILD_DETECTED => {
                        HandleCancelActivity(TRUE as u32);
                        crate::gl!(uroom.state = UR_STATE_MAIN);
                    }
                    RFU_STATUS_FATAL_ERROR | RFU_STATUS_CONNECTION_ERROR => {
                        if IsUnionRoomListenTaskActive() == TRUE as u32 {
                            ScheduleFieldMessageAndExit(crate::global::Link::first(
                                &sText_TrainerAppearsBusy,
                            ));
                        } else {
                            ScheduleFieldMessageWithFollowupState(
                                UR_STATE_CANCEL_ACTIVITY_LINK_ERROR,
                                crate::global::Link::first(&sText_TrainerAppearsBusy),
                            );
                        }
                        gPlayerCurrActivity.set(IN_UNION_ROOM);
                    }
                    _ => {}
                }
                if gReceivedRemoteLinkPlayers.get() != 0 {
                    CreateTrainerCardInBuffer(
                        crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                        TRUE as u32,
                    );
                    CreateTask(Some(Task_ExchangeCards), 5);
                    crate::gl!(uroom.state = UR_STATE_COMMUNICATING_WAIT_FOR_DATA);
                }
            }
            UR_STATE_COMMUNICATING_WAIT_FOR_DATA => {
                if FuncIsActiveTask(Some(Task_ExchangeCards)) == 0 {
                    if gPlayerCurrActivity.get() == 68 {
                        ScheduleFieldMessageWithFollowupState(
                            UR_STATE_SEND_TRADE_REQUST,
                            crate::global::Link::first(&sText_AwaitingPlayersResponseAboutTrade),
                        );
                    } else {
                        crate::gl!(uroom.state = UR_STATE_DO_SOMETHING_PROMPT);
                    }
                }
            }
            30 => {
                if gReceivedRemoteLinkPlayers.get() == 0 {
                    HandleCancelActivity(FALSE as u32);
                    UpdateUnionRoomMemberFacing(
                        *taskData as u32,
                        *taskData.at(1) as u32,
                        crate::gl!(uroom.playerList).r(),
                    );
                    crate::gl!(uroom.state = UR_STATE_INIT_LINK);
                }
            }
            UR_STATE_DO_SOMETHING_PROMPT => {
                id = ConvPartnerUnameAndGetWhetherMetAlready(crate::gl!(
                    &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                ));
                playerGender = GetUnionRoomPlayerGender(
                    *taskData.at(1) as i32,
                    crate::gl!(uroom.playerList).r(),
                );
                ScheduleFieldMessageWithFollowupState(
                    UR_STATE_HANDLE_DO_SOMETHING_PROMPT_INPUT,
                    sHiDoSomethingTexts[id][playerGender],
                );
            }
            6 => {
                input = ListMenuHandler_AllItemsAvailable(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Loan::to(crate::gl!(&uroom.topListMenuWindowId)),
                    crate::global::Loan::to(crate::gl!(&uroom.topListMenuId)),
                    crate::global::Rom::of(&*sWindowTemplate_InviteToActivity)
                        .link()
                        .r(),
                    crate::global::Rom::of(&*sListMenuTemplate_InviteToActivity)
                        .link()
                        .r(),
                );
                if input != LIST_NOTHING_CHOSEN {
                    if gReceivedRemoteLinkPlayers.get() == 0 {
                        crate::gl!(uroom.state = UR_STATE_TRAINER_APPEARS_BUSY);
                    } else {
                        crate::gl!(uroom.partnerYesNoResponse = 0);
                        playerGender = GetUnionRoomPlayerGender(
                            *taskData.at(1) as i32,
                            crate::gl!(uroom.playerList).r(),
                        );
                        if input == LIST_CANCEL || input == IN_UNION_ROOM as i32 {
                            crate::gl!(uroom.playerSendBuffer[0] = IN_UNION_ROOM as u16);
                            Rfu_SendPacket(
                                crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0]))
                                    .cast(),
                            );
                            StringCopy(
                                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                                sIfYouWantToDoSomethingTexts[crate::gl!(gLinkPlayers[0].gender)]
                                    .rom(),
                            );
                            crate::gl!(uroom.state = UR_STATE_REQUEST_DECLINED);
                        } else {
                            gPlayerCurrActivity.set(input as u8);
                            sPlayerActivityGroupSize.set((input as u32 >> 8) as u8);
                            if gPlayerCurrActivity.get() == 65
                                && HasAtLeastTwoMonsOfLevel30OrLower() == 0
                            {
                                ScheduleFieldMessageWithFollowupState(
                                    UR_STATE_DO_SOMETHING_PROMPT as u32,
                                    crate::global::Link::first(&sText_NeedTwoMonsOfLevel30OrLower1),
                                );
                            } else {
                                crate::gl!(
                                    uroom.playerSendBuffer[0] =
                                        gPlayerCurrActivity.get() as u16 | IN_UNION_ROOM as u16
                                );
                                Rfu_SendPacket(
                                    crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0]))
                                        .cast(),
                                );
                                crate::gl!(uroom.state = UR_STATE_SEND_ACTIVITY_REQUEST);
                            }
                        }
                    }
                }
            }
            UR_STATE_TRAINER_APPEARS_BUSY => {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Rom::first(&sText_TrainerBattleBusy),
                );
                crate::gl!(uroom.state = UR_STATE_CANCEL_REQUEST_PRINT_MSG);
            }
            UR_STATE_SEND_ACTIVITY_REQUEST => {
                PollPartnerYesNoResponse(uroom);
                playerGender = GetUnionRoomPlayerGender(
                    *taskData.at(1) as i32,
                    crate::gl!(uroom.playerList).r(),
                );
                id = GetResponseIdx_InviteToURoomActivity(
                    crate::gl!(uroom.playerSendBuffer[0]) as i32 & 0x3F,
                );
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    sText_WaitOrShowCardTexts[playerGender][id],
                ) != 0
                {
                    *taskData.at(3) = 0;
                    crate::gl!(uroom.state = UR_STATE_WAIT_FOR_RESPONSE_TO_REQUEST);
                }
            }
            UR_STATE_REQUEST_DECLINED => {
                SetCloseLinkCallback();
                crate::gl!(uroom.state = UR_STATE_CANCEL_REQUEST_PRINT_MSG);
            }
            31 => {
                crate::gl!(uroom.playerSendBuffer[0] = 68);
                crate::gl!(uroom.playerSendBuffer[1] = crate::gl!(sUnionRoomTrade.species));
                crate::gl!(uroom.playerSendBuffer[2] = crate::gl!(sUnionRoomTrade.level));
                Rfu_SendPacket(
                    crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0])).cast(),
                );
                crate::gl!(uroom.state = UR_STATE_WAIT_FOR_RESPONSE_TO_REQUEST);
            }
            UR_STATE_WAIT_FOR_RESPONSE_TO_REQUEST => {
                if gReceivedRemoteLinkPlayers.get() == 0 {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::first(&sText_TrainerBattleBusy),
                    );
                    crate::gl!(uroom.state = UR_STATE_TRAINER_APPEARS_BUSY);
                } else {
                    PollPartnerYesNoResponse(uroom);
                    if crate::gl!(uroom.partnerYesNoResponse) == 81 {
                        if gPlayerCurrActivity.get() == ACTIVITY_CARD {
                            ViewURoomPartnerTrainerCard(
                                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                                uroom,
                                FALSE,
                            );
                            crate::gl!(uroom.state = UR_STATE_PRINT_CARD_INFO);
                        } else {
                            crate::gl!(uroom.state = UR_STATE_PRINT_START_ACTIVITY_MSG);
                        }
                    } else if crate::gl!(uroom.partnerYesNoResponse) == 82 {
                        crate::gl!(uroom.state = UR_STATE_REQUEST_DECLINED);
                        GetURoomActivityRejectMsg(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            gPlayerCurrActivity.get() as i32 | IN_UNION_ROOM as i32,
                            crate::gl!(gLinkPlayers[0].gender) as u32,
                        );
                        gPlayerCurrActivity.set(ACTIVITY_NONE);
                    }
                }
            }
            UR_STATE_DO_SOMETHING_PROMPT_2 => {
                id = ConvPartnerUnameAndGetWhetherMetAlready(crate::gl!(
                    &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                ));
                playerGender = GetUnionRoomPlayerGender(
                    *taskData.at(1) as i32,
                    crate::gl!(uroom.playerList).r(),
                );
                ScheduleFieldMessageWithFollowupState(
                    UR_STATE_HANDLE_DO_SOMETHING_PROMPT_INPUT,
                    sHiDoSomethingTexts[id][playerGender],
                );
            }
            UR_STATE_PRINT_CARD_INFO => {
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                ) != 0
                {
                    crate::gl!(uroom.state = UR_STATE_WAIT_FINISH_READING_CARD);
                    SetLinkStandbyCallback();
                    crate::gl!(uroom.partnerYesNoResponse = 0);
                    crate::gl!(uroom.recvActivityRequest[0] = 0);
                }
            }
            UR_STATE_WAIT_FINISH_READING_CARD => {
                if IsLinkTaskFinished() != 0 {
                    if GetMultiplayerId() == 0 {
                        StringCopy(
                            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                            crate::global::View::of_cell(crate::gl!(
                                &gLinkPlayers[GetMultiplayerId() as i32 ^ 1].name[0]
                            )),
                        );
                        id = PlayerHasMetTrainerBefore(
                            crate::gl!(gLinkPlayers[1].trainerId) as u16,
                            crate::global::Loan::to(crate::gl!(&gLinkPlayers[1].name[0])),
                        );
                        StringExpandPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            sAwaitingResponseTexts[id].rom(),
                        );
                        crate::gl!(uroom.state = UR_STATE_PRINT_CONTACT_MSG);
                    } else {
                        crate::gl!(uroom.state = UR_STATE_DO_SOMETHING_PROMPT_2);
                    }
                }
            }
            19 => match UnionRoomHandleYesNo(
                crate::global::Loan::to(crate::gl!(&uroom.textState)),
                FALSE as u32,
            ) {
                0 => {
                    CopyBgTilemapBufferToVram(0);
                    gPlayerCurrActivity.set(69);
                    UpdateGameData_SetActivity(69, 0, TRUE as u32);
                    TryConnectToUnionRoomParent(
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                                .rfu
                                .name[0]
                        )),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                                .rfu
                                .data
                        )),
                        gPlayerCurrActivity.get(),
                    );
                    crate::gl!(uroom.unreadPlayerId = *taskData.at(1) as u16);
                    crate::gl!(uroom.state = UR_STATE_TRY_ACCEPT_CHAT_REQUEST_DELAY);
                    *taskData.at(3) = 0;
                }
                1 | MENU_B_PRESSED => {
                    playerGender = GetUnionRoomPlayerGender(
                        *taskData.at(1) as i32,
                        crate::gl!(uroom.playerList).r(),
                    );
                    ScheduleFieldMessageAndExit(sDeclineChatTexts[playerGender]);
                }
                _ => {}
            },
            UR_STATE_TRY_ACCEPT_CHAT_REQUEST_DELAY => {
                if ({
                    *taskData.at(2) += 1;
                    *taskData.at(2)
                }) > 60
                {
                    crate::gl!(uroom.state = UR_STATE_TRY_ACCEPT_CHAT_REQUEST);
                    *taskData.at(2) = 0;
                }
            }
            UR_STATE_TRY_ACCEPT_CHAT_REQUEST => {
                match RfuGetStatus() {
                    RFU_STATUS_NEW_CHILD_DETECTED => {
                        HandleCancelActivity(TRUE as u32);
                        crate::gl!(uroom.state = UR_STATE_MAIN);
                    }
                    RFU_STATUS_FATAL_ERROR | RFU_STATUS_CONNECTION_ERROR => {
                        playerGender = GetUnionRoomPlayerGender(
                            *taskData.at(1) as i32,
                            crate::gl!(uroom.playerList).r(),
                        );
                        UpdateGameData_SetActivity(84, 0, TRUE as u32);
                        if IsUnionRoomListenTaskActive() == TRUE as u32 {
                            ScheduleFieldMessageAndExit(sChatDeclinedTexts[playerGender]);
                        } else {
                            ScheduleFieldMessageWithFollowupState(
                                UR_STATE_CANCEL_ACTIVITY_LINK_ERROR,
                                sChatDeclinedTexts[playerGender],
                            );
                        }
                    }
                    RFU_STATUS_CHILD_SEND_COMPLETE => {
                        crate::gl!(uroom.state = UR_STATE_ACCEPT_CHAT_REQUEST);
                    }
                    _ => {}
                }
                *taskData.at(3) += 1;
            }
            UR_STATE_ACCEPT_CHAT_REQUEST => {
                if RfuHasErrored() != 0 {
                    playerGender = GetUnionRoomPlayerGender(
                        *taskData.at(1) as i32,
                        crate::gl!(uroom.playerList).r(),
                    );
                    UpdateGameData_SetActivity(84, 0, TRUE as u32);
                    if IsUnionRoomListenTaskActive() == TRUE as u32 {
                        ScheduleFieldMessageAndExit(sChatDeclinedTexts[playerGender]);
                    } else {
                        ScheduleFieldMessageWithFollowupState(
                            UR_STATE_CANCEL_ACTIVITY_LINK_ERROR,
                            sChatDeclinedTexts[playerGender],
                        );
                    }
                }
                if gReceivedRemoteLinkPlayers.get() != 0 {
                    crate::gl!(uroom.state = UR_STATE_START_ACTIVITY_FREE_UROOM);
                }
            }
            UR_STATE_PLAYER_CONTACTED_YOU => {
                PlaySE(SE_DING_DONG);
                StopUnionRoomLinkManager();
                crate::gl!(uroom.state = UR_STATE_RECV_CONTACT_DATA);
                crate::gl!(uroom.recvActivityRequest[0] = 0);
            }
            UR_STATE_RECV_CONTACT_DATA => {
                if RfuHasErrored() != 0 {
                    HandleCancelActivity(FALSE as u32);
                    crate::gl!(uroom.state = UR_STATE_INIT_LINK);
                } else if gReceivedRemoteLinkPlayers.get() != 0 {
                    CreateTrainerCardInBuffer(
                        crate::global::Loan::to(crate::gl!(&gBlockSendBuffer[0])).cast(),
                        TRUE as u32,
                    );
                    CreateTask(Some(Task_ExchangeCards), 5);
                    crate::gl!(uroom.state = UR_STATE_WAIT_FOR_CONTACT_DATA);
                }
            }
            UR_STATE_WAIT_FOR_CONTACT_DATA => {
                ReceiveUnionRoomActivityPacket(uroom);
                if FuncIsActiveTask(Some(Task_ExchangeCards)) == 0 {
                    crate::gl!(uroom.state = UR_STATE_PRINT_CONTACT_MSG);
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::View::of_cell(crate::gl!(&gLinkPlayers[1].name[0])),
                    );
                    id = PlayerHasMetTrainerBefore(
                        crate::gl!(gLinkPlayers[1].trainerId) as u16,
                        crate::global::Loan::to(crate::gl!(&gLinkPlayers[1].name[0])),
                    );
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        sPlayerContactedYouTexts[id].rom(),
                    );
                }
            }
            UR_STATE_PRINT_CONTACT_MSG => {
                ReceiveUnionRoomActivityPacket(uroom);
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                ) != 0
                {
                    crate::gl!(uroom.state = UR_STATE_HANDLE_CONTACT_DATA);
                }
            }
            UR_STATE_HANDLE_CONTACT_DATA => {
                ReceiveUnionRoomActivityPacket(uroom);
                if HandleContactFromOtherPlayer(uroom) != 0
                    && crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
                {
                    Rfu_DisconnectPlayerById(1);
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::first(&sText_ChatEnded),
                    );
                    crate::gl!(uroom.state = UR_STATE_CANCEL_REQUEST_PRINT_MSG);
                }
            }
            UR_STATE_RECV_ACTIVITY_REQUEST => {
                ScheduleFieldMessageWithFollowupState(
                    UR_STATE_HANDLE_ACTIVITY_REQUEST,
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                );
            }
            9 => match UnionRoomHandleYesNo(
                crate::global::Loan::to(crate::gl!(&uroom.textState)),
                FALSE as u32,
            ) {
                0 => {
                    crate::gl!(uroom.playerSendBuffer[0] = 81);
                    if gPlayerCurrActivity.get() == 69 {
                        UpdateGameData_SetActivity(
                            gPlayerCurrActivity.get() | IN_UNION_ROOM,
                            GetLinkPlayerInfoFlags(1) as u32,
                            FALSE as u32,
                        );
                    } else {
                        UpdateGameData_SetActivity(
                            gPlayerCurrActivity.get() | IN_UNION_ROOM,
                            GetLinkPlayerInfoFlags(1) as u32,
                            1,
                        );
                    }
                    crate::gl!(
                        (crate::gl!(uroom.spawnPlayer).r()).players[0].newPlayerCountdown = 0
                    );
                    *taskData.at(3) = 0;
                    if gPlayerCurrActivity.get() == 65 {
                        if HasAtLeastTwoMonsOfLevel30OrLower() == 0 {
                            crate::gl!(uroom.playerSendBuffer[0] = 82);
                            Rfu_SendPacket(
                                crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0]))
                                    .cast(),
                            );
                            crate::gl!(uroom.state = UR_STATE_DECLINE_ACTIVITY_REQUEST);
                            StringCopy(
                                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                                crate::global::Rom::first(&sText_NeedTwoMonsOfLevel30OrLower2),
                            );
                        } else {
                            Rfu_SendPacket(
                                crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0]))
                                    .cast(),
                            );
                            crate::gl!(uroom.state = UR_STATE_PRINT_START_ACTIVITY_MSG);
                        }
                    } else if gPlayerCurrActivity.get() == 72 {
                        Rfu_SendPacket(
                            crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0])).cast(),
                        );
                        ViewURoomPartnerTrainerCard(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            uroom,
                            TRUE,
                        );
                        crate::gl!(uroom.state = UR_STATE_PRINT_CARD_INFO);
                    } else {
                        Rfu_SendPacket(
                            crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0])).cast(),
                        );
                        crate::gl!(uroom.state = UR_STATE_PRINT_START_ACTIVITY_MSG);
                    }
                }
                1 | MENU_B_PRESSED => {
                    crate::gl!(uroom.playerSendBuffer[0] = 82);
                    Rfu_SendPacket(
                        crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0])).cast(),
                    );
                    crate::gl!(uroom.state = UR_STATE_DECLINE_ACTIVITY_REQUEST);
                    GetYouDeclinedTheOfferMessage(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        gPlayerCurrActivity.get(),
                    );
                }
                _ => {}
            },
            UR_STATE_DECLINE_ACTIVITY_REQUEST => {
                SetCloseLinkCallback();
                crate::gl!(uroom.state = UR_STATE_CANCEL_REQUEST_PRINT_MSG);
            }
            UR_STATE_CANCEL_REQUEST_PRINT_MSG => {
                if gReceivedRemoteLinkPlayers.get() == 0 {
                    gPlayerCurrActivity.set(IN_UNION_ROOM);
                    ScheduleFieldMessageWithFollowupState(
                        UR_STATE_CANCEL_REQUEST_RESTART_LINK,
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    );
                    crate::c::fill(
                        crate::global::Loan::to(crate::gl!(&uroom.playerSendBuffer[0]))
                            .cast::<u8>(),
                        0,
                        12,
                    );
                    crate::gl!(uroom.recvActivityRequest[0] = 0);
                    crate::gl!(uroom.partnerYesNoResponse = 0);
                }
            }
            37 => {
                crate::gl!(uroom.state = UR_STATE_INIT_LINK);
                HandleCancelActivity(FALSE as u32);
            }
            UR_STATE_PRINT_START_ACTIVITY_MSG => {
                GetURoomActivityStartMsg(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    gPlayerCurrActivity.get() | IN_UNION_ROOM,
                );
                ScheduleFieldMessageWithFollowupState(
                    UR_STATE_START_ACTIVITY_LINK,
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                );
            }
            14 => {
                SetLinkStandbyCallback();
                crate::gl!(uroom.state = UR_STATE_START_ACTIVITY_WAIT_FOR_LINK);
            }
            UR_STATE_START_ACTIVITY_WAIT_FOR_LINK => {
                if IsLinkTaskFinished() != 0 {
                    crate::gl!(uroom.state = UR_STATE_START_ACTIVITY_FREE_UROOM);
                }
            }
            UR_STATE_START_ACTIVITY_FREE_UROOM => {
                Free(crate::gl!(uroom.spawnPlayer).cast());
                Free(crate::gl!(uroom.playerList).cast());
                Free(crate::gl!(uroom.incomingParentList).cast());
                Free(crate::gl!(uroom.incomingChildList).cast());
                DestroyTask(crate::gl!(uroom.searchTaskId));
                DestroyUnionRoomPlayerSprites(crate::global::Loan::to(crate::gl!(
                    &uroom.spriteIds[0]
                )));
                crate::gl!(uroom.state = UR_STATE_START_ACTIVITY_FADE);
            }
            UR_STATE_START_ACTIVITY_FADE => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
                crate::gl!(uroom.state = UR_STATE_START_ACTIVITY);
            }
            UR_STATE_START_ACTIVITY => {
                if UpdatePaletteFade() == 0 {
                    DestroyUnionRoomPlayerObjects();
                    DestroyTask(taskId);
                    Free(crate::gl!(sWirelessLinkMain.uRoom).cast());
                    CreateTask_StartActivity();
                }
            }
            UR_STATE_INTERACT_WITH_ATTENDANT => {
                if (*GetHostRfuGameData()).tradeSpecies() == SPECIES_NONE {
                    crate::gl!(uroom.state = UR_STATE_REGISTER_PROMPT);
                } else {
                    if (*GetHostRfuGameData()).tradeSpecies() == SPECIES_EGG as u16 {
                        StringCopy(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            crate::global::Rom::first(&sText_CancelRegistrationOfEgg),
                        );
                    } else {
                        StringCopy(
                            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                            crate::global::Rom::first(
                                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                                    &crate::data::data_tables::gSpeciesNames,
                                ))[(*GetHostRfuGameData()).tradeSpecies()],
                            ),
                        );
                        ConvertIntToDecimalStringN(
                            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                            (*GetHostRfuGameData()).tradeLevel() as i32,
                            STR_CONV_MODE_LEFT_ALIGN,
                            3,
                        );
                        StringExpandPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            crate::global::Rom::first(&sText_CancelRegistrationOfMon),
                        );
                    }
                    ScheduleFieldMessageWithFollowupState(
                        UR_STATE_CANCEL_REGISTRATION_PROMPT,
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    );
                }
            }
            UR_STATE_REGISTER_PROMPT => {
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Link::first(&sText_RegisterMonAtTradingBoard),
                ) != 0
                {
                    crate::gl!(uroom.state = UR_STATE_REGISTER_PROMPT_HANDLE_INPUT);
                }
            }
            UR_STATE_REGISTER_PROMPT_HANDLE_INPUT => {
                input = ListMenuHandler_AllItemsAvailable(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Loan::to(crate::gl!(&uroom.tradeBoardMainWindowId)),
                    crate::global::Loan::to(crate::gl!(&uroom.tradeBoardHeaderWindowId)),
                    crate::global::Rom::of(&*sWindowTemplate_RegisterForTrade)
                        .link()
                        .r(),
                    crate::global::Rom::of(&*sListMenuTemplate_RegisterForTrade)
                        .link()
                        .r(),
                );
                if input != LIST_NOTHING_CHOSEN {
                    if input == LIST_CANCEL || input == 3 {
                        crate::gl!(uroom.state = UR_STATE_MAIN);
                        HandleCancelActivity(TRUE as u32);
                    } else {
                        match input {
                            1 => {
                                ScheduleFieldMessageWithFollowupState(
                                    UR_STATE_REGISTER_SELECT_MON_FADE,
                                    crate::global::Link::first(&sText_WhichMonWillYouOffer),
                                );
                            }
                            2 => {
                                ScheduleFieldMessageWithFollowupState(
                                    UR_STATE_REGISTER_PROMPT_HANDLE_INPUT as u32,
                                    crate::global::Link::first(&sText_TradingBoardInfo),
                                );
                            }
                            _ => {}
                        }
                    }
                }
            }
            53 => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
                crate::gl!(uroom.state = UR_STATE_REGISTER_SELECT_MON);
            }
            UR_STATE_REGISTER_SELECT_MON => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    crate::gl!(sUnionRoomTrade.state = URTRADE_STATE_REGISTERING);
                    crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptUnionRoom));
                    ChooseMonForTradingBoard(
                        PARTY_MENU_TYPE_UNION_ROOM_REGISTER,
                        Some(CB2_ReturnToField),
                    );
                }
            }
            52 => {
                input = ListMenuHandler_AllItemsAvailable(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Loan::to(crate::gl!(&uroom.tradeBoardMainWindowId)),
                    crate::global::Loan::to(crate::gl!(&uroom.tradeBoardHeaderWindowId)),
                    crate::global::Rom::of(&*sWindowTemplate_TradingBoardRequestType)
                        .link()
                        .r(),
                    crate::global::Rom::of(&*sMenuTemplate_TradingBoardRequestType)
                        .link()
                        .r(),
                );
                if input != LIST_NOTHING_CHOSEN {
                    match input {
                        LIST_CANCEL | 18 => {
                            ResetUnionRoomTrade(crate::gl!(&sUnionRoomTrade));
                            SetTradeBoardRegisteredMonInfo(0, 0, 0);
                            ScheduleFieldMessageAndExit(crate::global::Link::first(
                                &sText_RegistrationCanceled,
                            ));
                        }
                        _ => {
                            crate::gl!(sUnionRoomTrade.r#type = input as u16);
                            crate::gl!(uroom.state = UR_STATE_REGISTER_COMPLETE);
                        }
                    }
                }
            }
            UR_STATE_REGISTER_COMPLETE => {
                SetTradeBoardRegisteredMonInfo(
                    crate::gl!(sUnionRoomTrade.r#type) as u32,
                    crate::gl!(sUnionRoomTrade.playerSpecies) as u32,
                    crate::gl!(sUnionRoomTrade.playerLevel) as u32,
                );
                ScheduleFieldMessageAndExit(crate::global::Link::first(
                    &sText_RegistrationCompleted,
                ));
            }
            44 => match UnionRoomHandleYesNo(
                crate::global::Loan::to(crate::gl!(&uroom.textState)),
                FALSE as u32,
            ) {
                0 => {
                    crate::gl!(uroom.state = UR_STATE_CANCEL_REGISTRATION);
                }
                1 | MENU_B_PRESSED => {
                    HandleCancelActivity(TRUE as u32);
                    crate::gl!(uroom.state = UR_STATE_MAIN);
                }
                _ => {}
            },
            UR_STATE_CANCEL_REGISTRATION => {
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Link::first(&sText_RegistrationCanceled2),
                ) != 0
                {
                    SetTradeBoardRegisteredMonInfo(0, 0, 0);
                    ResetUnionRoomTrade(crate::gl!(&sUnionRoomTrade));
                    HandleCancelActivity(TRUE as u32);
                    crate::gl!(uroom.state = UR_STATE_MAIN);
                }
            }
            UR_STATE_CHECK_TRADING_BOARD => {
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Link::first(&sText_XCheckedTradingBoard),
                ) != 0
                {
                    crate::gl!(uroom.state = UR_STATE_TRADING_BOARD_LOAD);
                }
            }
            UR_STATE_TRADING_BOARD_LOAD => {
                UR_ClearBg0();
                crate::gl!(uroom.state = UR_STATE_TRADING_BOARD_HANDLE_INPUT);
            }
            UR_STATE_TRADING_BOARD_HANDLE_INPUT => {
                input = TradeBoardMenuHandler(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Loan::to(crate::gl!(&uroom.tradeBoardMainWindowId)),
                    crate::global::Loan::to(crate::gl!(&uroom.tradeBoardListMenuId)),
                    crate::global::Loan::to(crate::gl!(&uroom.tradeBoardHeaderWindowId)),
                    crate::global::Rom::of(&*sWindowTemplate_TradingBoardMain)
                        .link()
                        .r(),
                    crate::global::Rom::of(&*sTradeBoardListMenuTemplate)
                        .link()
                        .r(),
                    crate::gl!(uroom.playerList).r(),
                );
                if input != LIST_NOTHING_CHOSEN {
                    match input {
                        LIST_CANCEL | 8 => {
                            HandleCancelActivity(TRUE as u32);
                            crate::gl!(uroom.state = UR_STATE_MAIN);
                        }
                        _ => {
                            UR_ClearBg0();
                            match IsRequestedTradeInPlayerParty(
                                crate::gl!(
                                    (crate::gl!(uroom.playerList).r()).players[input]
                                        .rfu
                                        .data
                                        .tradeType()
                                ) as u32,
                                crate::gl!(
                                    (crate::gl!(uroom.playerList).r()).players[input]
                                        .rfu
                                        .data
                                        .tradeSpecies()
                                ) as u32,
                            ) {
                                UR_TRADE_MATCH => {
                                    CopyAndTranslatePlayerName(
                                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                                        crate::gl!(
                                            &(crate::gl!(uroom.playerList).r()).players[input]
                                        ),
                                    );
                                    ScheduleFieldMessageWithFollowupState(
                                        UR_STATE_TRADE_PROMPT,
                                        crate::global::Link::first(&sText_AskTrainerToMakeTrade),
                                    );
                                    *taskData.at(1) = input as i16;
                                }
                                UR_TRADE_NOTYPE => {
                                    CopyAndTranslatePlayerName(
                                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                                        crate::gl!(
                                            &(crate::gl!(uroom.playerList).r()).players[input]
                                        ),
                                    );
                                    StringCopy(
                                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                                        crate::global::Rom::first(
                                            &(*crate::c::view::<CArray<CArray<u8, 7>, 18>, _>(
                                                &crate::data::battle_main::gTypeNames,
                                            ))[crate::gl!(
                                                (crate::gl!(uroom.playerList).r()).players[input]
                                                    .rfu
                                                    .data
                                                    .tradeType()
                                            )],
                                        ),
                                    );
                                    ScheduleFieldMessageWithFollowupState(
                                        UR_STATE_TRADING_BOARD_LOAD as u32,
                                        crate::global::Link::first(&sText_DontHaveTypeTrainerWants),
                                    );
                                }
                                UR_TRADE_NOEGG => {
                                    CopyAndTranslatePlayerName(
                                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                                        crate::gl!(
                                            &(crate::gl!(uroom.playerList).r()).players[input]
                                        ),
                                    );
                                    StringCopy(
                                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                                        crate::global::Rom::first(
                                            &(*crate::c::view::<CArray<CArray<u8, 7>, 18>, _>(
                                                &crate::data::battle_main::gTypeNames,
                                            ))[crate::gl!(
                                                (crate::gl!(uroom.playerList).r()).players[input]
                                                    .rfu
                                                    .data
                                                    .tradeType()
                                            )],
                                        ),
                                    );
                                    ScheduleFieldMessageWithFollowupState(
                                        UR_STATE_TRADING_BOARD_LOAD as u32,
                                        crate::global::Link::first(&sText_DontHaveEggTrainerWants),
                                    );
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            49 => match UnionRoomHandleYesNo(
                crate::global::Loan::to(crate::gl!(&uroom.textState)),
                FALSE as u32,
            ) {
                0 => {
                    crate::gl!(uroom.state = UR_STATE_TRADE_SELECT_MON);
                }
                MENU_B_PRESSED | 1 => {
                    HandleCancelActivity(TRUE as u32);
                    crate::gl!(uroom.state = UR_STATE_MAIN);
                }
                _ => {}
            },
            UR_STATE_TRADE_SELECT_MON => {
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Link::first(&sText_WhichMonWillYouOffer),
                ) != 0
                {
                    crate::gl!(sUnionRoomTrade.state = URTRADE_STATE_OFFERING);
                    crate::c::copy(
                        crate::global::Loan::to(crate::gl!(&gRfuPartnerCompatibilityData))
                            .cast::<u8>(),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                                .rfu
                                .data
                                .compatibility
                        ))
                        .cast::<u8>(),
                        4,
                    );
                    gUnionRoomRequestedMonType.set(crate::gl!(
                        (crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                            .rfu
                            .data
                            .tradeType()
                    ) as u8);
                    gUnionRoomOfferedSpecies.set(crate::gl!(
                        (crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                            .rfu
                            .data
                            .tradeSpecies()
                    ));
                    crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptUnionRoom));
                    ChooseMonForTradingBoard(
                        PARTY_MENU_TYPE_UNION_ROOM_TRADE,
                        Some(CB2_ReturnToField),
                    );
                    CopyPlayerListToBuffer(uroom);
                    crate::gl!(sUnionRoomTrade.offerPlayerId = *taskData.at(1) as u8);
                }
            }
            UR_STATE_TRADE_OFFER_MON => {
                gPlayerCurrActivity.set(68);
                TryConnectToUnionRoomParent(
                    crate::global::Loan::to(crate::gl!(
                        &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                            .rfu
                            .name[0]
                    )),
                    crate::global::Loan::to(crate::gl!(
                        &(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]
                            .rfu
                            .data
                    )),
                    gPlayerCurrActivity.get(),
                );
                CopyAndTranslatePlayerName(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::gl!(&(crate::gl!(uroom.playerList).r()).players[*taskData.at(1)]),
                );
                UR_PrintFieldMessage(sCommunicatingWaitTexts[2]);
                crate::gl!(uroom.state = UR_STATE_TRY_COMMUNICATING);
            }
            UR_STATE_PRINT_AND_EXIT => {
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                ) != 0
                {
                    HandleCancelActivity(TRUE as u32);
                    UpdateUnionRoomMemberFacing(
                        *taskData as u32,
                        *taskData.at(1) as u32,
                        crate::gl!(uroom.playerList).r(),
                    );
                    crate::gl!(uroom.state = UR_STATE_MAIN);
                }
            }
            UR_STATE_PRINT_MSG
                if PrintOnTextbox(
                    crate::global::Loan::to(crate::gl!(&uroom.textState)),
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                ) != 0 =>
            {
                crate::gl!(uroom.state = crate::gl!(uroom.stateAfterPrint));
            }
            _ => {}
        }
    }
}
pub fn SetUsingUnionRoomStartMenu() {
    if InUnionRoom() == TRUE as u32 {
        gSpecialVar_Result.set(UR_INTERACT_START_MENU);
    }
}
fn ReceiveUnionRoomActivityPacket(data: &crate::global::Global<WirelessLink_URoom>) {
    if crate::gl!(gRecvCmds[1][1]) != 0
        && crate::gl!(gRecvCmds[1][0]) as i32 & RFUCMD_MASK == RFUCMD_SEND_PACKET
    {
        crate::gl!(data.recvActivityRequest[0] = crate::gl!(gRecvCmds[1][1]));
        if crate::gl!(gRecvCmds[1][1]) == 68 {
            crate::gl!(data.recvActivityRequest[1] = crate::gl!(gRecvCmds[1][2]));
            crate::gl!(data.recvActivityRequest[2] = crate::gl!(gRecvCmds[1][3]));
        }
    }
}
fn HandleContactFromOtherPlayer(uroom: crate::global::Ref<WirelessLink_URoom>) -> u32 {
    if crate::gl!(uroom.recvActivityRequest[0]) != 0 {
        let id: i32 = GetChatLeaderActionRequestMessage(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::gl!(gLinkPlayers[1].gender) as u32,
            crate::global::Loan::to(crate::gl!(&uroom.recvActivityRequest[0])),
            uroom,
        );
        if id == 0 {
            return TRUE as u32;
        } else if id == 1 {
            crate::gl!(uroom.state = UR_STATE_RECV_ACTIVITY_REQUEST);
            gPlayerCurrActivity.set(crate::gl!(uroom.recvActivityRequest[0]) as u8);
            return FALSE as u32;
        } else if id == 2 {
            crate::gl!(uroom.state = UR_STATE_CANCEL_REQUEST_PRINT_MSG);
            SetCloseLinkCallback();
            return FALSE as u32;
        }
    }
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn InitUnionRoom() {
    let mut data: &crate::global::Global<WirelessLink_URoom> = crate::global::nothing();
    crate::gl!(sUnionRoomPlayerName[0] = EOS);
    CreateTask(Some(Task_InitUnionRoom), 0);
    crate::gl!(sWirelessLinkMain.uRoom = crate::gl!(sWirelessLinkMain.uRoom));
    crate::gl!(
        sWirelessLinkMain.uRoom = {
            data = AllocZeroed(620).seen();
            crate::global::Loan::to(data)
        }
    );
    sURoom.follow(crate::gl!(sWirelessLinkMain.uRoom));
    crate::gl!(data.state = 0);
    crate::gl!(data.textState = 0);
    crate::gl!(data.unknown = 0);
    crate::gl!(data.unreadPlayerId = 0);
    crate::gl!(sUnionRoomPlayerName[0] = EOS);
}
pub(crate) fn Task_InitUnionRoom(taskId: u8) {
    let mut text: CArray<u8, 32> = zeroed();
    let data: &crate::global::Global<WirelessLink_URoom> = crate::gl!(sWirelessLinkMain.uRoom).r();
    match crate::gl!(data.state) {
        0 => {
            crate::gl!(data.state = 1);
        }
        1 => {
            SetHostRfuGameData(ACTIVITY_SEARCH, 0, 0);
            SetWirelessCommType1();
            OpenLink();
            InitializeRfuLinkManager_EnterUnionRoom();
            RfuSetIgnoreError(TRUE as u32);
            crate::gl!(data.state = 2);
        }
        2 => {
            crate::gl!(data.incomingChildList = crate::global::Link::alloc_zeroed(112));
            ClearIncomingPlayerList(crate::gl!(data.incomingChildList).r(), RFU_CHILD_MAX);
            crate::gl!(data.incomingParentList = crate::global::Link::alloc_zeroed(112));
            ClearIncomingPlayerList(crate::gl!(data.incomingParentList).r(), RFU_CHILD_MAX);
            crate::gl!(data.playerList = crate::global::Link::alloc_zeroed(256));
            ClearRfuPlayerList(
                crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
                MAX_UNION_ROOM_LEADERS as u8,
            );
            crate::gl!(data.spawnPlayer = crate::global::Link::alloc_zeroed(32));
            ClearRfuPlayerList(
                crate::global::Loan::to(crate::gl!(&(crate::gl!(data.spawnPlayer).r()).players[0])),
                1,
            );
            crate::gl!(
                data.searchTaskId = CreateTask_SearchForChildOrParent(
                    crate::gl!(data.incomingParentList).r(),
                    crate::gl!(data.incomingChildList).r(),
                    LINK_GROUP_UNION_ROOM_INIT,
                )
            );
            crate::gl!(data.state = 3);
        }
        3 => match HandlePlayerListUpdate() {
            PLIST_NEW_PLAYER | 2 => {
                if crate::gl!(sUnionRoomPlayerName[0]) == EOS {
                    for i in 0..MAX_UNION_ROOM_LEADERS {
                        if crate::gl!(
                            (crate::gl!(data.playerList).r()).players[i].groupScheduledAnim()
                        ) == UNION_ROOM_SPAWN_IN
                        {
                            CopyAndTranslatePlayerName(
                                crate::global::Loan::items(&mut text),
                                crate::gl!(&(crate::gl!(data.playerList).r()).players[i]),
                            );
                            if PlayerHasMetTrainerBefore(
                                ReadAsU16(crate::global::Loan::to(crate::gl!(
                                    &(crate::gl!(data.playerList).r()).players[i]
                                        .rfu
                                        .data
                                        .compatibility
                                        .playerTrainerId[0]
                                ))),
                                crate::global::Loan::items(&mut text),
                            ) != 0
                            {
                                StringCopy(
                                    crate::global::Loan::to(crate::gl!(&sUnionRoomPlayerName[0])),
                                    crate::global::Loan::items(&mut text).rom(),
                                );
                                break;
                            }
                        }
                    }
                }
            }
            PLIST_UNUSED => {}
            _ => {}
        },
        4 => {
            Free(crate::gl!(data.spawnPlayer).cast());
            Free(crate::gl!(data.playerList).cast());
            Free(crate::gl!(data.incomingParentList).cast());
            Free(crate::gl!(data.incomingChildList).cast());
            DestroyTask(crate::gl!(data.searchTaskId));
            Free(crate::gl!(sWirelessLinkMain.uRoom).cast());
            LinkRfu_Shutdown();
            DestroyTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn BufferUnionRoomPlayerName() -> u16 {
    if crate::gl!(sUnionRoomPlayerName[0]) != EOS {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::View::of_cell(crate::gl!(&sUnionRoomPlayerName[0])),
        );
        crate::gl!(sUnionRoomPlayerName[0] = EOS);
        return TRUE as u16;
    } else {
        return FALSE as u16;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn HandlePlayerListUpdate() -> u8 {
    let data: &crate::global::Global<WirelessLink_URoom> = crate::gl!(sWirelessLinkMain.uRoom).r();
    let mut retVal: i32 = PLIST_NONE;
    let mut i: i32 = 0;
    while i < RFU_CHILD_MAX as i32 {
        if ArePlayersDifferent(
            crate::gl!(&(crate::gl!(data.incomingParentList).r()).players[i].rfu),
            crate::global::Rom::of(&*sUnionRoomPlayer_DummyRfu)
                .link()
                .r(),
        ) == TRUE
        {
            crate::gl!(
                (crate::gl!(data.spawnPlayer).r()).players[0].rfu =
                    crate::gl!((crate::gl!(data.incomingParentList).r()).players[i].rfu)
            );
            crate::gl!((crate::gl!(data.spawnPlayer).r()).players[0].timeoutCounter = 0);
            crate::gl!(
                (crate::gl!(data.spawnPlayer).r()).players[0]
                    .set_groupScheduledAnim(UNION_ROOM_SPAWN_IN)
            );
            crate::gl!((crate::gl!(data.spawnPlayer).r()).players[0].newPlayerCountdown = 1);
            return PLIST_CONTACTED;
        }
        i += 1;
    }
    for j in 0..(MAX_UNION_ROOM_LEADERS as u8) {
        if crate::gl!((crate::gl!(data.playerList).r()).players[j].groupScheduledAnim())
            != UNION_ROOM_SPAWN_NONE
        {
            i = GetNewIncomingPlayerId(
                crate::gl!(&(crate::gl!(data.playerList).r()).players[j]),
                crate::global::Loan::to(crate::gl!(
                    &(crate::gl!(data.incomingChildList).r()).players[0]
                )),
            ) as i32;
            if i != 0xFF {
                if crate::gl!((crate::gl!(data.playerList).r()).players[j].groupScheduledAnim())
                    == UNION_ROOM_SPAWN_IN
                {
                    if ArePlayerDataDifferent(
                        crate::gl!(&(crate::gl!(data.playerList).r()).players[j].rfu),
                        crate::gl!(&(crate::gl!(data.incomingChildList).r()).players[i].rfu),
                    ) != 0
                    {
                        crate::gl!(
                            (crate::gl!(data.playerList).r()).players[j].rfu =
                                crate::gl!((crate::gl!(data.incomingChildList).r()).players[i].rfu)
                        );
                        crate::gl!(
                            (crate::gl!(data.playerList).r()).players[j].newPlayerCountdown = 64
                        );
                        retVal = PLIST_NEW_PLAYER as i32;
                    } else if crate::gl!(
                        (crate::gl!(data.playerList).r()).players[j].newPlayerCountdown
                    ) != 0
                    {
                        crate::gl!(
                            (crate::gl!(data.playerList).r()).players[j].newPlayerCountdown -= 1
                        );
                        if crate::gl!(
                            (crate::gl!(data.playerList).r()).players[j].newPlayerCountdown
                        ) == 0
                        {
                            retVal = PLIST_RECENT_UPDATE;
                        }
                    }
                } else {
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[j]
                            .set_groupScheduledAnim(UNION_ROOM_SPAWN_IN)
                    );
                    crate::gl!((crate::gl!(data.playerList).r()).players[j].newPlayerCountdown = 0);
                    retVal = PLIST_RECENT_UPDATE;
                }
                crate::gl!((crate::gl!(data.playerList).r()).players[j].timeoutCounter = 0);
            } else if crate::gl!((crate::gl!(data.playerList).r()).players[j].groupScheduledAnim())
                != UNION_ROOM_SPAWN_OUT
            {
                crate::gl!((crate::gl!(data.playerList).r()).players[j].timeoutCounter += 1);
                if crate::gl!((crate::gl!(data.playerList).r()).players[j].timeoutCounter) >= 600 {
                    crate::gl!(
                        (crate::gl!(data.playerList).r()).players[j]
                            .set_groupScheduledAnim(UNION_ROOM_SPAWN_OUT)
                    );
                    retVal = PLIST_RECENT_UPDATE;
                }
            } else if crate::gl!((crate::gl!(data.playerList).r()).players[j].groupScheduledAnim())
                == UNION_ROOM_SPAWN_OUT
            {
                crate::gl!((crate::gl!(data.playerList).r()).players[j].timeoutCounter += 1);
                if crate::gl!((crate::gl!(data.playerList).r()).players[j].timeoutCounter) >= 900 {
                    ClearRfuPlayerList(
                        crate::global::Loan::to(crate::gl!(
                            &(crate::gl!(data.playerList).r()).players[j]
                        )),
                        1,
                    );
                }
            }
        }
    }
    for i in 0..(RFU_CHILD_MAX as i32) {
        if TryAddIncomingPlayerToList(
            crate::global::Loan::to(crate::gl!(&(crate::gl!(data.playerList).r()).players[0])),
            crate::gl!(&(crate::gl!(data.incomingChildList).r()).players[i]),
            MAX_UNION_ROOM_LEADERS as u8,
        ) != 0xFF
        {
            retVal = PLIST_NEW_PLAYER as i32;
        }
    }
    retVal as u8
}
pub(crate) fn Task_SearchForChildOrParent(taskId: u8) {
    let mut rfu: RfuPlayerData = zeroed();
    let mut list: crate::global::Loan<'_, crate::global::Link<RfuIncomingPlayerList>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            (crate::gl!(&raw gTasks[taskId].data[0]) as *mut c_void
                as *mut *mut RfuIncomingPlayerList)
                .cast(),
        )
    };
    let mut isParent: u8 = 0;
    for i in 0..(RFU_CHILD_MAX as i32) {
        isParent = Rfu_GetCompatiblePlayerData(
            crate::global::Loan::of(&mut rfu.data),
            crate::global::Loan::items(&mut rfu.name),
            i as u8,
        );
        if IsPartnerActivityAcceptable(rfu.data.activity() as u32, task_get(taskId, 4) as u32) == 0
        {
            rfu = *sUnionRoomPlayer_DummyRfu;
        }
        if rfu.data.compatibility.language() == LANGUAGE_JAPANESE as u16 {
            rfu = *sUnionRoomPlayer_DummyRfu;
        }
        if isParent == 0 {
            for j in 0..i {
                if ArePlayersDifferent(
                    crate::global::cell(&raw mut (*(*list.at(1))).players[j].rfu),
                    crate::global::lend(&mut rfu),
                ) == 0
                {
                    rfu = *sUnionRoomPlayer_DummyRfu;
                }
            }
            (*(*list.at(1))).players[i].rfu = rfu;
            (*(*list.at(1))).players[i].set_active(ArePlayersDifferent(
                crate::global::cell(&raw mut (*(*list.at(1))).players[i].rfu),
                crate::global::Rom::of(&*sUnionRoomPlayer_DummyRfu)
                    .link()
                    .r(),
            ));
        } else {
            (*(*list)).players[i].rfu = rfu;
            let different = ArePlayersDifferent(
                crate::global::cell(&raw mut (*(*list)).players[i].rfu),
                crate::global::Rom::of(&*sUnionRoomPlayer_DummyRfu)
                    .link()
                    .r(),
            );
            (*(*list)).players[i].set_active(different);
        }
    }
}
fn CreateTask_SearchForChildOrParent(
    parentList: crate::global::Ref<RfuIncomingPlayerList>,
    childList: crate::global::Ref<RfuIncomingPlayerList>,
    linkGroup: u32,
) -> u8 {
    let taskId: u8 = CreateTask(Some(Task_SearchForChildOrParent), 0);
    let mut data: crate::global::Loan<'_, crate::global::Link<RfuIncomingPlayerList>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            (crate::gl!(&raw gTasks[taskId].data[0]) as *mut c_void
                as *mut *mut RfuIncomingPlayerList)
                .cast(),
        )
    };
    *data = crate::global::Loan::to(parentList);
    *data.at(1) = crate::global::Loan::to(childList);
    task_set(taskId, 4, linkGroup as i16);
    taskId
}
pub(crate) fn Task_ListenForCompatiblePartners(taskId: u8) {
    let mut list: crate::global::Loan<'_, crate::global::Link<RfuIncomingPlayerList>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            (crate::gl!(&raw gTasks[taskId].data[0]) as *mut c_void
                as *mut *mut RfuIncomingPlayerList)
                .cast(),
        )
    };
    for i in 0..(RFU_CHILD_MAX as i32) {
        Rfu_GetCompatiblePlayerData(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(&raw mut (*(*list)).players[i].rfu.data)
            },
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((*(*list)).players[i].rfu.name.as_mut_ptr())
            },
            i as u8,
        );
        if IsPartnerActivityAcceptable(
            (*(*list)).players[i].rfu.data.activity() as u32,
            task_get(taskId, 2) as u32,
        ) == 0
        {
            (*(*list)).players[i].rfu = *sUnionRoomPlayer_DummyRfu;
        }
        for j in 0..i {
            if ArePlayersDifferent(
                crate::global::cell(&raw mut (*(*list)).players[j].rfu),
                crate::global::cell(&raw mut (*(*list)).players[i].rfu),
            ) == 0
            {
                (*(*list)).players[i].rfu = *sUnionRoomPlayer_DummyRfu;
            }
        }
        let different = ArePlayersDifferent(
            crate::global::cell(&raw mut (*(*list)).players[i].rfu),
            crate::global::Rom::of(&*sUnionRoomPlayer_DummyRfu)
                .link()
                .r(),
        );
        (*(*list)).players[i].set_active(different);
    }
}
fn HasWonderCardOrNewsByLinkGroup(
    data: &crate::global::Global<RfuGameData>,
    linkGroup: i16,
) -> u32 {
    if linkGroup == LINK_GROUP_WONDER_CARD as i16 {
        if crate::gl!(data.compatibility.hasCard()) == 0 {
            return FALSE as u32;
        } else {
            return TRUE as u32;
        }
    } else if linkGroup == LINK_GROUP_WONDER_NEWS {
        if crate::gl!(data.compatibility.hasNews()) == 0 {
            return FALSE as u32;
        } else {
            return TRUE as u32;
        }
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Task_ListenForWonderDistributor(taskId: u8) {
    let mut list: crate::global::Loan<'_, crate::global::Link<RfuIncomingPlayerList>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            (crate::gl!(&raw gTasks[taskId].data[0]) as *mut c_void
                as *mut *mut RfuIncomingPlayerList)
                .cast(),
        )
    };
    for i in 0..(RFU_CHILD_MAX as i32) {
        if Rfu_GetWonderDistributorPlayerData(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(&raw mut (*(*list)).players[i].rfu.data)
            },
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((*(*list)).players[i].rfu.name.as_mut_ptr())
            },
            i as u8,
        ) != 0
        {
            HasWonderCardOrNewsByLinkGroup(
                crate::global::cell(&raw mut (*(*list)).players[i].rfu.data),
                task_get(taskId, 2),
            );
        }
        let different = ArePlayersDifferent(
            crate::global::cell(&raw mut (*(*list)).players[i].rfu),
            crate::global::Rom::of(&*sUnionRoomPlayer_DummyRfu)
                .link()
                .r(),
        );
        (*(*list)).players[i].set_active(different);
    }
}
fn CreateTask_ListenForCompatiblePartners(
    list: crate::global::Ref<RfuIncomingPlayerList>,
    linkGroup: u32,
) -> u8 {
    let taskId: u8 = CreateTask(Some(Task_ListenForCompatiblePartners), 0);
    let mut oldList: crate::global::Loan<'_, crate::global::Link<RfuIncomingPlayerList>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            (crate::gl!(&raw gTasks[taskId].data[0]) as *mut c_void
                as *mut *mut RfuIncomingPlayerList)
                .cast(),
        )
    };
    *oldList = crate::global::Loan::to(list);
    task_set(taskId, 2, linkGroup as i16);
    taskId
}
fn CreateTask_ListenForWonderDistributor(
    list: crate::global::Ref<RfuIncomingPlayerList>,
    linkGroup: u32,
) -> u8 {
    let taskId: u8 = CreateTask(Some(Task_ListenForWonderDistributor), 0);
    let mut oldList: crate::global::Loan<'_, crate::global::Link<RfuIncomingPlayerList>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            (crate::gl!(&raw gTasks[taskId].data[0]) as *mut c_void
                as *mut *mut RfuIncomingPlayerList)
                .cast(),
        )
    };
    *oldList = crate::global::Loan::to(list);
    task_set(taskId, 2, linkGroup as i16);
    taskId
}
fn UR_PrintFieldMessage(src: crate::global::Loan<'_, u8>) -> u32 {
    LoadMessageBoxAndBorderGfx();
    DrawDialogueFrame(0, TRUE);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        src.rom(),
    );
    AddTextPrinterWithCustomSpeedForMessage(FALSE, 1);
    FALSE as u32
}
fn UR_RunTextPrinters() -> u32 {
    if RunTextPrintersAndIsPrinter0Active() == 0 {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PrintOnTextbox(
    mut textState: crate::global::Loan<'_, u8>,
    str: crate::global::Loan<'_, u8>,
) -> u8 {
    match *textState {
        0 => {
            LoadMessageBoxAndBorderGfx();
            DrawDialogueFrame(0, TRUE);
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                str.rom(),
            );
            AddTextPrinterForMessage_2(TRUE);
            *textState += 1;
        }
        1 if RunTextPrintersAndIsPrinter0Active() == 0 => {
            *textState = 0;
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
fn UnionRoomHandleYesNo(mut state: crate::global::Loan<'_, u8>, noDraw: u32) -> i8 {
    let mut input: i8 = 0;
    match *state {
        0 => {
            if noDraw != 0 {
                return -3;
            }
            DisplayYesNoMenuDefaultYes();
            *state += 1;
        }
        1 => {
            if noDraw != 0 {
                EraseYesNoWindow();
                *state = 0;
                return -3;
            }
            input = Menu_ProcessInputNoWrapClearOnChoose();
            if input == MENU_B_PRESSED || input == 0 || input == 1 {
                *state = 0;
                return input;
            }
        }
        _ => {}
    }
    MENU_NOTHING_CHOSEN
}
fn CreateTradeBoardWindow(template: &crate::global::Global<WindowTemplate>) -> u8 {
    let windowId: u8 = AddWindow(&template.get()) as u8;
    DrawStdWindowFrame(windowId, FALSE);
    FillWindowPixelBuffer(windowId, 255);
    PrintUnionRoomText(
        windowId,
        FONT_NORMAL,
        crate::global::Link::first(&sText_NameWantedOfferLv),
        8,
        1,
        UR_COLOR_TRADE_BOARD_OTHER,
    );
    CopyWindowToVram(windowId, COPYWIN_GFX);
    PutWindowTilemap(windowId);
    windowId
}
fn DeleteTradeBoardWindow(windowId: u8) {
    RemoveWindow(windowId);
}
fn ListMenuHandler_AllItemsAvailable(
    mut state: crate::global::Loan<'_, u8>,
    mut windowId: crate::global::Loan<'_, u8>,
    mut listMenuId: crate::global::Loan<'_, u8>,
    winTemplate: &crate::global::Global<WindowTemplate>,
    menuTemplate: &crate::global::Global<ListMenuTemplate>,
) -> i32 {
    let mut maxWidth: i32 = 0;
    let mut input: i32 = 0;
    let mut winTemplateCopy: WindowTemplate = zeroed();
    match *state {
        0 => {
            winTemplateCopy = winTemplate.get();
            maxWidth = Intl_GetListMenuWidth(crate::global::Loan::to(menuTemplate));
            if winTemplateCopy.width as i32 > maxWidth {
                winTemplateCopy.width = maxWidth as u8;
            }
            if winTemplateCopy.tilemapLeft as i32 + winTemplateCopy.width as i32
                >= DISPLAY_TILE_WIDTH as i32
            {
                winTemplateCopy.tilemapLeft = (if 29 - winTemplateCopy.width as i32 >= 0 {
                    29 - winTemplateCopy.width as i32
                } else {
                    0
                }) as u8;
            }
            *windowId = AddWindow(&winTemplateCopy) as u8;
            DrawStdWindowFrame(*windowId, FALSE);
            crate::gl!(gMultiuseListMenuTemplate = menuTemplate.get());
            crate::gl!(gMultiuseListMenuTemplate.windowId = *windowId);
            *listMenuId = ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 0);
            CopyWindowToVram(*windowId, COPYWIN_MAP);
            *state += 1;
        }
        1 => {
            input = ListMenu_ProcessInput(*listMenuId);
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                DestroyListMenuTask(
                    *listMenuId,
                    crate::global::Link::NULL,
                    crate::global::Link::NULL,
                );
                ClearStdWindowAndFrame(*windowId, TRUE);
                RemoveWindow(*windowId);
                *state = 0;
                return input;
            } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                DestroyListMenuTask(
                    *listMenuId,
                    crate::global::Link::NULL,
                    crate::global::Link::NULL,
                );
                ClearStdWindowAndFrame(*windowId, TRUE);
                RemoveWindow(*windowId);
                *state = 0;
                return LIST_CANCEL;
            }
        }
        _ => {}
    }
    LIST_NOTHING_CHOSEN
}
fn TradeBoardMenuHandler(
    mut state: crate::global::Loan<'_, u8>,
    mut mainWindowId: crate::global::Loan<'_, u8>,
    mut listMenuId: crate::global::Loan<'_, u8>,
    mut headerWindowId: crate::global::Loan<'_, u8>,
    winTemplate: &crate::global::Global<WindowTemplate>,
    menuTemplate: &crate::global::Global<ListMenuTemplate>,
    list: &crate::global::Global<RfuPlayerList>,
) -> i32 {
    let mut input: i32 = 0;
    let mut idx: i32 = 0;
    match *state {
        0 => {
            *headerWindowId = CreateTradeBoardWindow(
                crate::global::Rom::of(&*sWindowTemplate_TradingBoardHeader)
                    .link()
                    .r(),
            );
            *mainWindowId = AddWindow(&winTemplate.get()) as u8;
            DrawStdWindowFrame(*mainWindowId, FALSE);
            crate::gl!(gMultiuseListMenuTemplate = menuTemplate.get());
            crate::gl!(gMultiuseListMenuTemplate.windowId = *mainWindowId);
            *listMenuId = ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 1);
            *state += 1;
        }
        1 => {
            CopyWindowToVram(*mainWindowId, COPYWIN_MAP);
            *state += 1;
        }
        2 => {
            input = ListMenu_ProcessInput(*listMenuId);
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                if input == 8 || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                    DestroyListMenuTask(
                        *listMenuId,
                        crate::global::Link::NULL,
                        crate::global::Link::NULL,
                    );
                    RemoveWindow(*mainWindowId);
                    DeleteTradeBoardWindow(*headerWindowId);
                    *state = 0;
                    return LIST_CANCEL;
                } else {
                    idx = GetIndexOfNthTradeBoardOffer(
                        crate::global::Loan::to(crate::gl!(&list.players[0])),
                        input,
                    );
                    if idx >= 0 {
                        DestroyListMenuTask(
                            *listMenuId,
                            crate::global::Link::NULL,
                            crate::global::Link::NULL,
                        );
                        RemoveWindow(*mainWindowId);
                        DeleteTradeBoardWindow(*headerWindowId);
                        *state = 0;
                        return idx;
                    } else {
                        PlaySE(SE_WALL_HIT);
                    }
                }
            }
        }
        _ => {}
    }
    LIST_NOTHING_CHOSEN
}
fn UR_ClearBg0() {
    FillBgTilemapBufferRect(0, 0, 0, 0, 32, 32, 0);
    CopyBgTilemapBufferToVram(0);
}
fn JoinGroup_EnableScriptContexts() {
    ScriptContext_Enable();
}
fn PrintUnionRoomText(
    windowId: u8,
    fontId: u8,
    str: crate::global::Link<u8>,
    x: u8,
    y: u8,
    colorIdx: u8,
) {
    let mut printerTemplate: TextPrinterTemplate = zeroed();
    printerTemplate.currentChar = str.rom();
    printerTemplate.windowId = windowId;
    printerTemplate.fontId = fontId;
    printerTemplate.x = x;
    printerTemplate.y = y;
    printerTemplate.currentX = x;
    printerTemplate.currentY = y;
    printerTemplate.set_unk(0);
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_useAlternateDownArrow(FALSE);
    match colorIdx {
        UR_COLOR_DEFAULT => {
            printerTemplate.letterSpacing = 0;
            printerTemplate.lineSpacing = 0;
            printerTemplate.set_fgColor(TEXT_COLOR_DARK_GRAY);
            printerTemplate.set_bgColor(TEXT_COLOR_WHITE);
            printerTemplate.set_shadowColor(TEXT_COLOR_LIGHT_GRAY);
        }
        UR_COLOR_RED => {
            printerTemplate.letterSpacing = 0;
            printerTemplate.lineSpacing = 0;
            printerTemplate.set_fgColor(TEXT_COLOR_RED);
            printerTemplate.set_bgColor(TEXT_COLOR_WHITE);
            printerTemplate.set_shadowColor(TEXT_COLOR_LIGHT_RED);
        }
        UR_COLOR_GREEN => {
            printerTemplate.letterSpacing = 0;
            printerTemplate.lineSpacing = 0;
            printerTemplate.set_fgColor(TEXT_COLOR_GREEN);
            printerTemplate.set_bgColor(TEXT_COLOR_WHITE);
            printerTemplate.set_shadowColor(TEXT_COLOR_LIGHT_GREEN);
        }
        UR_COLOR_WHITE => {
            printerTemplate.letterSpacing = 0;
            printerTemplate.lineSpacing = 0;
            printerTemplate.set_fgColor(TEXT_COLOR_WHITE);
            printerTemplate.set_bgColor(TEXT_COLOR_WHITE);
            printerTemplate.set_shadowColor(TEXT_COLOR_LIGHT_GRAY);
        }
        UR_COLOR_CANCEL => {
            printerTemplate.letterSpacing = 0;
            printerTemplate.lineSpacing = 0;
            printerTemplate.set_fgColor(TEXT_COLOR_WHITE);
            printerTemplate.set_bgColor(TEXT_COLOR_DARK_GRAY);
            printerTemplate.set_shadowColor(TEXT_COLOR_LIGHT_GRAY);
        }
        UR_COLOR_TRADE_BOARD_SELF => {
            printerTemplate.letterSpacing = 0;
            printerTemplate.lineSpacing = 0;
            printerTemplate.set_fgColor(TEXT_COLOR_LIGHT_GREEN);
            printerTemplate.set_bgColor(TEXT_DYNAMIC_COLOR_6);
            printerTemplate.set_shadowColor(TEXT_COLOR_LIGHT_BLUE);
        }
        UR_COLOR_TRADE_BOARD_OTHER => {
            printerTemplate.letterSpacing = 0;
            printerTemplate.lineSpacing = 0;
            printerTemplate.set_fgColor(TEXT_DYNAMIC_COLOR_5);
            printerTemplate.set_bgColor(TEXT_DYNAMIC_COLOR_6);
            printerTemplate.set_shadowColor(TEXT_COLOR_LIGHT_BLUE);
        }
        _ => {}
    }
    AddTextPrinter(&printerTemplate, TEXT_SKIP_DRAW, None);
}
fn ClearRfuPlayerList(players: crate::global::Loan<'_, RfuPlayer>, count: u8) {
    for i in 0..(count as i32) {
        (*players.at(i)).rfu = *sUnionRoomPlayer_DummyRfu;
        (*players.at(i)).timeoutCounter = 255;
        (*players.at(i)).set_groupScheduledAnim(UNION_ROOM_SPAWN_NONE);
        (*players.at(i)).set_useRedText(FALSE);
        (*players.at(i)).newPlayerCountdown = 0;
    }
}
fn ClearIncomingPlayerList(list: &crate::global::Global<RfuIncomingPlayerList>, count: u8) {
    for i in 0..(RFU_CHILD_MAX as i32) {
        crate::gl!(list.players[i].rfu = *sUnionRoomPlayer_DummyRfu);
        crate::gl!(list.players[i].set_active(FALSE));
    }
}
fn ArePlayersDifferent(
    player1: &crate::global::Global<RfuPlayerData>,
    player2: &crate::global::Global<RfuPlayerData>,
) -> u8 {
    for i in 0..2i32 {
        if crate::gl!(player1.data.compatibility.playerTrainerId[i])
            != crate::gl!(player2.data.compatibility.playerTrainerId[i])
        {
            return TRUE;
        }
    }
    for i in 0..8i32 {
        if crate::gl!(player1.name[i]) != crate::gl!(player2.name[i]) {
            return TRUE;
        }
    }
    FALSE
}
fn ArePlayerDataDifferent(
    player1: &crate::global::Global<RfuPlayerData>,
    player2: &crate::global::Global<RfuPlayerData>,
) -> u32 {
    if crate::gl!(player1.data.activity()) != crate::gl!(player2.data.activity()) {
        return TRUE as u32;
    }
    if crate::gl!(player1.data.startedActivity()) != crate::gl!(player2.data.startedActivity()) {
        return TRUE as u32;
    }
    for i in 0..(RFU_CHILD_MAX as i32) {
        if crate::gl!(player1.data.partnerInfo[i]) != crate::gl!(player2.data.partnerInfo[i]) {
            return TRUE as u32;
        }
    }
    if crate::gl!(player1.data.tradeSpecies()) != crate::gl!(player2.data.tradeSpecies()) {
        return TRUE as u32;
    }
    if crate::gl!(player1.data.tradeType()) != crate::gl!(player2.data.tradeType()) {
        return TRUE as u32;
    }
    FALSE as u32
}
fn GetNewIncomingPlayerId(
    player: &crate::global::Global<RfuPlayer>,
    incomingPlayer: crate::global::Loan<'_, RfuIncomingPlayer>,
) -> u32 {
    let mut result: u8 = 0xFF;
    for i in 0..(RFU_CHILD_MAX as i32) {
        if (*incomingPlayer.at(i)).active() != 0
            && ArePlayersDifferent(
                crate::gl!(&player.rfu),
                crate::gl!(&(incomingPlayer.at(i).r()).rfu),
            ) == 0
        {
            result = i as u8;
            (*incomingPlayer.at(i)).set_active(FALSE);
        }
    }
    result as u32
}
fn TryAddIncomingPlayerToList(
    players: crate::global::Loan<'_, RfuPlayer>,
    incomingPlayer: &crate::global::Global<RfuIncomingPlayer>,
    max: u8,
) -> u8 {
    if crate::gl!(incomingPlayer.active()) != 0 {
        for i in 0..(max as i32) {
            if (*players.at(i)).groupScheduledAnim() == UNION_ROOM_SPAWN_NONE {
                (*players.at(i)).rfu = crate::gl!(incomingPlayer.rfu);
                (*players.at(i)).timeoutCounter = 0;
                (*players.at(i)).set_groupScheduledAnim(UNION_ROOM_SPAWN_IN);
                (*players.at(i)).newPlayerCountdown = 64;
                crate::gl!(incomingPlayer.set_active(FALSE));
                return i as u8;
            }
        }
    }
    0xFF
}
fn PrintGroupMemberOnWindow(
    windowId: u8,
    mut x: u8,
    y: u8,
    player: &crate::global::Global<RfuPlayer>,
    colorIdx: u8,
    id: u8,
) {
    let mut activity: u8 = 0;
    let mut trainerId: CArray<u8, 6> = zeroed();
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        id as i32 + 1,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    StringAppend(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::first(&sText_Colon),
    );
    PrintUnionRoomText(
        windowId,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x,
        y,
        UR_COLOR_DEFAULT,
    );
    x += 18;
    activity = crate::gl!(player.rfu.data.activity());
    if crate::gl!(player.groupScheduledAnim()) == UNION_ROOM_SPAWN_IN
        && activity as i32 & IN_UNION_ROOM as i32 == 0
    {
        CopyAndTranslatePlayerName(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), player);
        PrintUnionRoomText(
            windowId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            x,
            y,
            colorIdx,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::items(&mut trainerId),
            crate::gl!(player.rfu.data.compatibility.playerTrainerId[0]) as i32
                | (crate::gl!(player.rfu.data.compatibility.playerTrainerId[1]) as i32) << 8,
            STR_CONV_MODE_LEADING_ZEROS,
            5,
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::first(&sText_ID),
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Loan::items(&mut trainerId).rom(),
        );
        PrintUnionRoomText(
            windowId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
                0x88,
            ) as u8,
            y,
            colorIdx,
        );
    }
}
fn PrintGroupCandidateOnWindow(
    windowId: u8,
    x: u8,
    y: u8,
    player: &crate::global::Global<RfuPlayer>,
    colorIdx: u8,
    id: u8,
) {
    let mut trainerId: CArray<u8, 6> = zeroed();
    if crate::gl!(player.groupScheduledAnim()) == UNION_ROOM_SPAWN_IN {
        CopyAndTranslatePlayerName(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), player);
        PrintUnionRoomText(
            windowId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            x,
            y,
            colorIdx,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::items(&mut trainerId),
            crate::gl!(player.rfu.data.compatibility.playerTrainerId[0]) as i32
                | (crate::gl!(player.rfu.data.compatibility.playerTrainerId[1]) as i32) << 8,
            STR_CONV_MODE_LEADING_ZEROS,
            5,
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Rom::first(&sText_ID),
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Loan::items(&mut trainerId).rom(),
        );
        PrintUnionRoomText(
            windowId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            GetStringRightAlignXOffset(
                FONT_NORMAL as i32,
                crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
                0x68,
            ) as u8,
            y,
            colorIdx,
        );
    }
}
fn IsPlayerFacingTradingBoard() -> u32 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    if x != 9 {
        return FALSE as u32;
    }
    if y != 8 {
        return FALSE as u32;
    }
    if crate::gl!(gPlayerAvatar.tileTransitionState) == T_TILE_CENTER
        || crate::gl!(gPlayerAvatar.tileTransitionState) == T_NOT_MOVING
    {
        return TRUE as u32;
    }
    FALSE as u32
}
fn GetResponseIdx_InviteToURoomActivity(activity: i32) -> u32 {
    match activity {
        5 => {
            return 1;
        }
        4 => {
            return 2;
        }
        8 => {
            return 3;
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
fn ConvPartnerUnameAndGetWhetherMetAlready(player: &crate::global::Global<RfuPlayer>) -> u32 {
    let mut name: CArray<u8, 30> = zeroed();
    CopyAndTranslatePlayerName(crate::global::Loan::items(&mut name), player);
    PlayerHasMetTrainerBefore(
        ReadAsU16(crate::global::Loan::to(crate::gl!(
            &player.rfu.data.compatibility.playerTrainerId[0]
        ))),
        crate::global::Loan::items(&mut name),
    )
}
fn UnionRoomGetPlayerInteractionResponse(
    list: &crate::global::Global<RfuPlayerList>,
    overrideGender: u8,
    playerIdx: u8,
    mut playerGender: u32,
) -> i32 {
    let mut metBefore: u32 = 0;
    let player: &crate::global::Global<RfuPlayer> = crate::gl!(&list.players[playerIdx]);
    if crate::gl!(player.rfu.data.startedActivity()) == 0 && overrideGender == 0 {
        CopyAndTranslatePlayerName(crate::global::Loan::to(crate::gl!(&gStringVar1[0])), player);
        metBefore = PlayerHasMetTrainerBefore(
            ReadAsU16(crate::global::Loan::to(crate::gl!(
                &player.rfu.data.compatibility.playerTrainerId[0]
            ))),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        if crate::gl!(player.rfu.data.activity()) == 69 {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                sJoinChatTexts[metBefore][playerGender].rom(),
            );
            return 2;
        } else {
            UR_PrintFieldMessage(sCommunicatingWaitTexts[metBefore]);
            return 1;
        }
    } else {
        CopyAndTranslatePlayerName(crate::global::Loan::to(crate::gl!(&gStringVar1[0])), player);
        if overrideGender != 0 {
            playerGender = (crate::gl!(
                player.rfu.data.compatibility.playerTrainerId[overrideGender as i32 + 1]
            ) >> 3) as u32
                & 1;
        }
        match crate::gl!(player.rfu.data.activity()) as i32 & 0x3F {
            1 => {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    sBattleReactionTexts[playerGender][Random() % 4].rom(),
                );
            }
            4 => {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    sTradeReactionTexts[playerGender][Random() as i32 % 2].rom(),
                );
            }
            5 => {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    sChatReactionTexts[playerGender][Random() % 4].rom(),
                );
            }
            8 => {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    sTrainerCardReactionTexts[playerGender][Random() % 2].rom(),
                );
            }
            _ => {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Rom::first(&sText_TrainerAppearsBusy),
                );
            }
        }
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn ItemPrintFunc_EmptyList(windowId: u8, itemId: u32, y: u8) {}
fn TradeBoardPrintItemInfo(
    windowId: u8,
    y: u8,
    data: &crate::global::Global<RfuGameData>,
    playerName: crate::global::Link<u8>,
    colorIdx: u8,
) {
    let mut levelStr: CArray<u8, 4> = zeroed();
    let species: u16 = crate::gl!(data.tradeSpecies());
    let r#type: u8 = crate::gl!(data.tradeType()) as u8;
    let level: u8 = crate::gl!(data.tradeLevel());
    PrintUnionRoomText(windowId, FONT_NORMAL, playerName, 8, y, colorIdx);
    if species == SPECIES_EGG as u16 {
        PrintUnionRoomText(
            windowId,
            FONT_NORMAL,
            crate::global::Link::first(&sText_EggTrade),
            68,
            y,
            colorIdx,
        );
    } else {
        BlitMenuInfoIcon(windowId, r#type + 1, 68, y as u16);
        PrintUnionRoomText(
            windowId,
            FONT_NORMAL,
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[species],
            ),
            118,
            y,
            colorIdx,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::items(&mut levelStr),
            level as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            3,
        );
        PrintUnionRoomText(
            windowId,
            FONT_NORMAL,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(levelStr.as_mut_ptr())
            },
            198,
            y,
            colorIdx,
        );
    }
}
pub(crate) fn TradeBoardListMenuItemPrintFunc(windowId: u8, itemId: u32, y: u8) {
    let leader: &crate::global::Global<WirelessLink_Leader> =
        crate::gl!(sWirelessLinkMain.leader).r();
    let mut gameData: &crate::global::Global<RfuGameData> = crate::global::nothing();
    let mut j: i32 = 0;
    let mut playerName: CArray<u8, 9> = zeroed();
    if itemId == LIST_HEADER as u32 && y == (*sTradeBoardListMenuTemplate).upText_Y() {
        gameData = GetHostRfuGameData().r();
        if crate::gl!(gameData.tradeSpecies()) != SPECIES_NONE {
            TradeBoardPrintItemInfo(
                windowId,
                y,
                gameData,
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
                UR_COLOR_TRADE_BOARD_SELF,
            );
        }
    } else {
        j = 0;
        for i in 0..MAX_UNION_ROOM_LEADERS {
            if crate::gl!((crate::gl!(leader.playerList).r()).players[i].groupScheduledAnim())
                == UNION_ROOM_SPAWN_IN
                && crate::gl!(
                    (crate::gl!(leader.playerList).r()).players[i]
                        .rfu
                        .data
                        .tradeSpecies()
                ) != SPECIES_NONE
            {
                j += 1;
            }
            if j as u32 == itemId + 1 {
                CopyAndTranslatePlayerName(
                    crate::global::Loan::items(&mut playerName),
                    crate::gl!(&(crate::gl!(leader.playerList).r()).players[i]),
                );
                TradeBoardPrintItemInfo(
                    windowId,
                    y,
                    crate::gl!(&(crate::gl!(leader.playerList).r()).players[i].rfu.data),
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(playerName.as_mut_ptr())
                    },
                    UR_COLOR_TRADE_BOARD_OTHER,
                );
                break;
            }
        }
    }
}
fn GetIndexOfNthTradeBoardOffer(players: crate::global::Loan<'_, RfuPlayer>, n: i32) -> i32 {
    let mut j: i32 = 0;
    for i in 0..MAX_UNION_ROOM_LEADERS {
        if (*players.at(i)).groupScheduledAnim() == UNION_ROOM_SPAWN_IN
            && (*players.at(i)).rfu.data.tradeSpecies() != SPECIES_NONE
        {
            j += 1;
        }
        if j == n + 1 {
            return i;
        }
    }
    -1
}
fn GetUnionRoomPlayerGender(playerIdx: i32, list: &crate::global::Global<RfuPlayerList>) -> i32 {
    crate::gl!(list.players[playerIdx].rfu.data.playerGender()) as i32
}
fn IsRequestedTradeInPlayerParty(r#type: u32, mut species: u32) -> i32 {
    let mut i: i32 = 0;
    if species == SPECIES_EGG {
        i = 0;
        while i < gPlayerPartyCount.get() as i32 {
            species = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG);
            if species == SPECIES_EGG {
                return UR_TRADE_MATCH;
            }
            i += 1;
        }
        return UR_TRADE_NOEGG;
    } else {
        i = 0;
        while i < gPlayerPartyCount.get() as i32 {
            species = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG);
            if (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .types[0] as u32
                == r#type
                || (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                    &crate::data::pokemon::gSpeciesInfo,
                ))[species]
                    .types[1] as u32
                    == r#type
            {
                return UR_TRADE_MATCH;
            }
            i += 1;
        }
        return UR_TRADE_NOTYPE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetURoomActivityRejectMsg(dst: crate::global::Loan<'_, u8>, acitivty: i32, playerGender: u32) {
    match acitivty {
        65 => {
            StringExpandPlaceholders(dst, sBattleDeclinedTexts[playerGender].rom());
        }
        69 => {
            StringExpandPlaceholders(dst, sChatDeclinedTexts[playerGender].rom());
        }
        68 => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_TradeOfferRejected));
        }
        72 => {
            StringExpandPlaceholders(dst, sShowTrainerCardDeclinedTexts[playerGender].rom());
        }
        _ => {}
    }
}
fn GetURoomActivityStartMsg(dst: crate::global::Loan<'_, u8>, acitivty: u8) {
    let mpId: u8 = GetMultiplayerId();
    let gender: u8 = {
        let gl_i4 = mpId as i32 ^ 1;
        crate::gl!(gLinkPlayers[gl_i4].gender)
    };
    match acitivty {
        65 => {
            StringCopy(dst, sStartActivityTexts[mpId][gender][0].rom());
        }
        68 => {
            StringCopy(dst, sStartActivityTexts[mpId][gender][2].rom());
        }
        69 => {
            StringCopy(dst, sStartActivityTexts[mpId][gender][1].rom());
        }
        _ => {}
    }
}
fn GetChatLeaderActionRequestMessage(
    dst: crate::global::Link<u8>,
    gender: u32,
    activityData: crate::global::Loan<'_, u16>,
    uroom: crate::global::Ref<WirelessLink_URoom>,
) -> i32 {
    let mut result: i32 = 0;
    let mut species: u16 = SPECIES_NONE;
    let mut i: i32 = 0;
    match *activityData {
        65 => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_BattleChallenge));
            result = 1;
        }
        69 => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_ChatInvitation));
            result = 1;
        }
        68 => {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&uroom.activityRequestStrbufs[0][0])),
                crate::gl!(sUnionRoomTrade.playerLevel) as i32,
                STR_CONV_MODE_LEFT_ALIGN,
                3,
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&uroom.activityRequestStrbufs[1][0])),
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!(sUnionRoomTrade.playerSpecies)],
                ),
            );
            i = 0;
            while i < RFU_CHILD_MAX as i32 {
                if crate::gl!((gRfuLinkStatus.r()).partner[i].serialNo) == RFU_SERIAL_GAME {
                    ConvertIntToDecimalStringN(
                        crate::global::Loan::to(crate::gl!(&uroom.activityRequestStrbufs[2][0])),
                        *activityData.at(2) as i32,
                        STR_CONV_MODE_LEFT_ALIGN,
                        3,
                    );
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&uroom.activityRequestStrbufs[3][0])),
                        crate::global::Rom::first(
                            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                                &crate::data::data_tables::gSpeciesNames,
                            ))[*activityData.at(1)],
                        ),
                    );
                    species = *activityData.at(1);
                    break;
                }
                i += 1;
            }
            if species == SPECIES_EGG as u16 {
                StringCopy(dst, crate::global::Rom::first(&sText_OfferToTradeEgg));
            } else {
                for i in 0..(RFU_CHILD_MAX as i32) {
                    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
                        i as u8,
                        crate::global::View::of_cell(crate::gl!(
                            &uroom.activityRequestStrbufs[i][0]
                        )),
                    );
                }
                DynamicPlaceholderTextUtil_ExpandPlaceholders(
                    dst,
                    crate::global::Rom::first(&sText_OfferToTradeMon),
                );
            }
            result = 1;
        }
        72 => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_ShowTrainerCard));
            result = 1;
        }
        64 => {
            StringExpandPlaceholders(dst, crate::global::Rom::first(&sText_ChatDropped));
            result = 2;
        }
        _ => {}
    }
    result
}
fn PollPartnerYesNoResponse(data: &crate::global::Global<WirelessLink_URoom>) -> u32 {
    if crate::gl!(gRecvCmds[0][1]) != 0 {
        if crate::gl!(gRecvCmds[0][1]) == 81 {
            crate::gl!(data.partnerYesNoResponse = 81);
            return TRUE as u32;
        } else if crate::gl!(gRecvCmds[0][1]) == 82 {
            crate::gl!(data.partnerYesNoResponse = 82);
            return TRUE as u32;
        }
    }
    FALSE as u32
}
pub fn InUnionRoom() -> u32 {
    (if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 25
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 60
    {
        TRUE as i32
    } else {
        FALSE as i32
    }) as u32
}
fn HasAtLeastTwoMonsOfLevel30OrLower() -> u32 {
    let mut count: i32 = 0;
    let mut i: i32 = 0;
    while i < gPlayerPartyCount.get() as i32 {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_LEVEL) <= UNION_ROOM_MAX_LEVEL as u32
            && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG) != SPECIES_EGG
        {
            count += 1;
        }
        i += 1;
    }
    if count > 1 {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ResetUnionRoomTrade(trade: &crate::global::Global<UnionRoomTrade>) {
    crate::gl!(trade.state = URTRADE_STATE_NONE);
    crate::gl!(trade.r#type = 0);
    crate::gl!(trade.playerPersonality = 0);
    crate::gl!(trade.playerSpecies = SPECIES_NONE);
    crate::gl!(trade.playerLevel = 0);
    crate::gl!(trade.species = SPECIES_NONE);
    crate::gl!(trade.level = 0);
    crate::gl!(trade.personality = 0);
}
#[unsafe(no_mangle)]
pub fn Script_ResetUnionRoomTrade() {
    ResetUnionRoomTrade(crate::gl!(&sUnionRoomTrade));
}
fn RegisterTradeMonAndGetIsEgg(monId: u32, trade: &crate::global::Global<UnionRoomTrade>) -> u32 {
    crate::gl!(
        trade.playerSpecies =
            GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_SPECIES_OR_EGG,) as u16
    );
    crate::gl!(
        trade.playerLevel = GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_LEVEL) as u16
    );
    crate::gl!(
        trade.playerPersonality =
            GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_PERSONALITY)
    );
    if crate::gl!(trade.playerSpecies) == SPECIES_EGG as u16 {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn RegisterTradeMon(monId: u32, trade: &crate::global::Global<UnionRoomTrade>) {
    crate::gl!(
        trade.species =
            GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_SPECIES_OR_EGG,) as u16
    );
    crate::gl!(trade.level = GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_LEVEL) as u16);
    crate::gl!(
        trade.personality = GetMonData2(crate::gl!(&gPlayerParty[monId]), MON_DATA_PERSONALITY)
    );
}
fn GetPartyPositionOfRegisteredMon(
    trade: &crate::global::Global<UnionRoomTrade>,
    multiplayerId: u8,
) -> u32 {
    let mut response: u16 = 0;
    let mut species: u16 = 0;
    let mut personality: u32 = 0;
    let mut cur_personality: u32 = 0;
    let mut cur_species: u16 = 0;
    if multiplayerId == 0 {
        species = crate::gl!(trade.playerSpecies);
        personality = crate::gl!(trade.playerPersonality);
    } else {
        species = crate::gl!(trade.species);
        personality = crate::gl!(trade.personality);
    }
    let mut i: i32 = 0;
    'l2: while i < gPlayerPartyCount.get() as i32 {
        'l1: {
            cur_personality = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_PERSONALITY);
            if cur_personality != personality {
                break 'l1;
            }
            cur_species = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG) as u16;
            if cur_species != species {
                break 'l1;
            }
            response = i as u16;
            break 'l2;
        }
        i += 1;
    }
    response as u32
}
fn HandleCancelActivity(setData: u32) {
    UR_ClearBg0();
    UnlockPlayerFieldControls();
    UnionRoom_UnlockPlayerAndChatPartner();
    gPlayerCurrActivity.set(ACTIVITY_NONE);
    if setData != 0 {
        SetTradeBoardRegisteredMonInfo(
            crate::gl!(sUnionRoomTrade.r#type) as u32,
            crate::gl!(sUnionRoomTrade.playerSpecies) as u32,
            crate::gl!(sUnionRoomTrade.playerLevel) as u32,
        );
        UpdateGameData_SetActivity(IN_UNION_ROOM, 0, 0);
    }
}
fn StartScriptInteraction() {
    LockPlayerFieldControls();
    FreezeObjects_WaitForPlayer();
}
fn GetActivePartnersInfo(data: &crate::global::Global<WirelessLink_URoom>) -> u8 {
    let mut retVal: u8 = PINFO_ACTIVE_FLAG;
    for i in 0..RFU_CHILD_MAX {
        if crate::gl!((crate::gl!(data.incomingParentList).r()).players[i].active()) != 0 {
            retVal |= crate::gl!(
                (crate::gl!(data.incomingParentList).r()).players[i]
                    .rfu
                    .data
                    .playerGender()
            ) << 3;
            retVal |= crate::gl!(
                (crate::gl!(data.incomingParentList).r()).players[i]
                    .rfu
                    .data
                    .compatibility
                    .playerTrainerId[0]
            ) & PINFO_TID_MASK;
            break;
        }
    }
    retVal
}
fn ViewURoomPartnerTrainerCard(
    unused: crate::global::Loan<'_, u8>,
    data: crate::global::Ref<WirelessLink_URoom>,
    isParent: u8,
) {
    let trainerCard: &crate::global::Global<TrainerCard> = {
        let gl_i0 = GetMultiplayerId() as i32 ^ 1;
        crate::gl!(&gTrainerCards[gl_i0])
    };
    DynamicPlaceholderTextUtil_Reset();
    StringCopy(
        crate::global::Loan::to(crate::gl!(&data.trainerCardStrBuffer[0][0])),
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                &crate::data::data_tables::gTrainerClassNames,
            ))[GetUnionRoomTrainerClass()],
        ),
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        0,
        crate::global::View::of_cell(crate::gl!(&data.trainerCardStrBuffer[0][0])),
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        1,
        crate::global::View::of_cell(crate::gl!(&trainerCard.playerName[0])),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&data.trainerCardColorStrBuffer[0])),
        sCardColorTexts[crate::gl!(trainerCard.stars)].rom(),
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        2,
        crate::global::View::of_cell(crate::gl!(&data.trainerCardColorStrBuffer[0])),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&data.trainerCardStrBuffer[2][0])),
        crate::gl!(trainerCard.caughtMonsCount) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        3,
        crate::global::View::of_cell(crate::gl!(&data.trainerCardStrBuffer[2][0])),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&data.trainerCardStrBuffer[3][0])),
        crate::gl!(trainerCard.playTimeHours) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&data.trainerCardStrBuffer[4][0])),
        crate::gl!(trainerCard.playTimeMinutes) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        4,
        crate::global::View::of_cell(crate::gl!(&data.trainerCardStrBuffer[3][0])),
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        5,
        crate::global::View::of_cell(crate::gl!(&data.trainerCardStrBuffer[4][0])),
    );
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&data.trainerCardMsgStrBuffer[0])),
        crate::global::Rom::first(&sText_TrainerCardInfoPage1),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::View::of_cell(crate::gl!(&data.trainerCardMsgStrBuffer[0])),
    );
    let mut n: i32 = crate::gl!(trainerCard.linkBattleWins) as i32;
    if n > 9999 {
        n = 9999;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&data.trainerCardStrBuffer[0][0])),
        n,
        STR_CONV_MODE_LEFT_ALIGN,
        4,
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        0,
        crate::global::View::of_cell(crate::gl!(&data.trainerCardStrBuffer[0][0])),
    );
    n = crate::gl!(trainerCard.linkBattleLosses) as i32;
    if n > 9999 {
        n = 9999;
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&data.trainerCardStrBuffer[1][0])),
        n,
        STR_CONV_MODE_LEFT_ALIGN,
        4,
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        2,
        crate::global::View::of_cell(crate::gl!(&data.trainerCardStrBuffer[1][0])),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&data.trainerCardStrBuffer[2][0])),
        crate::gl!(trainerCard.pokemonTrades) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        5,
    );
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        3,
        crate::global::View::of_cell(crate::gl!(&data.trainerCardStrBuffer[2][0])),
    );
    for i in 0..(TRAINER_CARD_PROFILE_LENGTH as i32) {
        CopyEasyChatWord(
            crate::global::Loan::to(crate::gl!(&data.trainerCardStrBuffer[i + 3][0])),
            crate::gl!(trainerCard.easyChatProfile[i]),
        );
        DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            i as u8 + 4,
            crate::global::View::of_cell(crate::gl!(&data.trainerCardStrBuffer[i + 3][0])),
        );
    }
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&data.trainerCardMsgStrBuffer[0])),
        crate::global::Rom::first(&sText_TrainerCardInfoPage2),
    );
    StringAppend(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::View::of_cell(crate::gl!(&data.trainerCardMsgStrBuffer[0])),
    );
    if isParent == TRUE {
        DynamicPlaceholderTextUtil_ExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&data.trainerCardMsgStrBuffer[0])),
            crate::global::Rom::first(&sText_FinishedCheckingPlayersTrainerCard),
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::View::of_cell(crate::gl!(&data.trainerCardMsgStrBuffer[0])),
        );
    } else if isParent == FALSE {
        DynamicPlaceholderTextUtil_ExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&data.trainerCardMsgStrBuffer[0])),
            sGladToMeetYouTexts[crate::gl!(trainerCard.gender)].rom(),
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::View::of_cell(crate::gl!(&data.trainerCardMsgStrBuffer[0])),
        );
    }
}
fn CopyAndTranslatePlayerName(
    dest: crate::global::Loan<'_, u8>,
    player: &crate::global::Global<RfuPlayer>,
) {
    StringCopy_PlayerName(
        dest,
        crate::global::View::of_cell(crate::gl!(&player.rfu.name[0])),
    );
    ConvertInternationalString(
        dest,
        crate::gl!(player.rfu.data.compatibility.language()) as u8,
    );
}
