//! Translated from `src/easy_chat.c` by tools/rustport/c2rs.py.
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
    clippy::explicit_counter_loop,
    clippy::int_plus_one,
    clippy::missing_transmute_annotations,
    clippy::too_many_arguments,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_labels,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    FillBgTilemapBufferRect_Palette0, GetBgY, HideBg, IsDma3ManagerBusyWithBgCopy,
    ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::event_data::{FlagGet, FlagSet, IsNationalPokedexEnabled};
use crate::event_object_movement::CreateObjectGraphicsSprite;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8006, gSpecialVar_Result};
use crate::field_weather::FadeScreen;
use crate::gpu_regs::SetGpuReg;
use crate::menu::{
    AddTextPrinterParameterized3, CreateYesNoMenu, DecompressAndLoadBgGfxUsingHeap,
    Menu_ProcessInputNoWrapClearOnChoose,
};
use crate::mystery_gift::GetQuestionnaireWordsPtr;
use crate::overworld::{
    CB2_ReturnToFieldContinueScript, CleanupOverworldWindowsAndTilemaps, IsOverworldLinkActive,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, ResetPaletteFade, TransferPlttBuffer,
    UpdatePaletteFade, gPaletteFade,
};
use crate::pokedex::{GetNationalPokedexCount, GetSetPokedexFlag};
use crate::pokemon::SpeciesToNationalPokedexNum;
use crate::random::Random;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::WriteColorChangeControlCode;
use crate::string_util::{gStringVar2, gStringVar3, gStringVar4};
use crate::task::{GetWordTaskArg, ResetTasks, RunTasks, SetWordTaskArg};
use crate::task::{gTasks, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::{DrawTextBorderOuter, LoadUserWindowBorderGfx};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect, FreeAllWindowBuffers,
    PutWindowTilemap,
};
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
/// `CopyToBgTilemapBufferRect` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBufferRect(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
) {
    {
        crate::bg::CopyToBgTilemapBufferRect(a0, a1.rom().cast(), a2, a3, a4, a5);
    }
}
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `DynamicPlaceholderTextUtil_ExpandPlaceholders` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_ExpandPlaceholders(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
) -> crate::global::Link<u8> {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_ExpandPlaceholders(
            a0 as _,
            a1.rom().cast(),
        )
        .cast()
    }
}
/// `DynamicPlaceholderTextUtil_SetPlaceholderPtr` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_SetPlaceholderPtr(a0: u8, a1: crate::global::Link<u8>) {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            a0,
            a1.rom().cast(),
        );
    }
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::Loan<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1.rom().cast(), a2)
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
/// `LoadSpriteSheets` with this module's view of its types.
#[inline]
fn LoadSpriteSheets(a0: crate::global::Loan<'_, SpriteSheet>) {
    crate::sprite::LoadSpriteSheets(a0.rom().cast());
}
/// `ShowFieldAutoScrollMessage` with this module's view of its types.
#[inline]
fn ShowFieldAutoScrollMessage(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::field_message_box::ShowFieldAutoScrollMessage(a0.rom().cast())
}
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringLength` with this module's view of its types.
#[inline]
fn StringLength(a0: crate::global::Loan<'_, u8>) -> u16 {
    crate::string_util::StringLength(a0.rom().cast())
}
/// `TVShowConvertInternationalString` with this module's view of its types.
#[inline]
fn TVShowConvertInternationalString(
    a0: crate::global::Loan<'_, u8>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
) {
    {
        crate::international_string_util::TVShowConvertInternationalString(
            a0 as _,
            a1.rom().cast(),
            a2,
        );
    }
}
/// `TrySetTrendyPhrase` with this module's view of its types.
#[inline]
fn TrySetTrendyPhrase(a0: crate::global::Loan<'_, u16>) -> u8 {
    crate::dewford_trend::TrySetTrendyPhrase(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const sDelayTimer: usize = 0;
const tState: usize = 0;
const sAnimateCursor: usize = 1;
const tType: usize = 1;
const tPersonType: usize = 7;
// Data tables (translate with cdata.py): sQuizLadyEasyChatScreens sEasyChatScreenTemplates sAlphabetGroupIdMap sMysteryGiftPhrase sBerryMasterWifePhrases sTriangleCursor_Pal sTriangleCursor_Gfx sScrollIndicator_Gfx sStartSelectButtons_Gfx sRSInterviewFrame_Pal sRSInterviewFrame_Gfx sTextInputFrameOrange_Pal sTextInputFrameGreen_Pal sTextInputFrame_Gfx sTitleText_Pal sText_Pal sPhraseFrameDimensions sEasyChatBgTemplates sEasyChatWindowTemplates sEasyChatYesNoWindowTemplate sText_Clear17 sEasyChatKeyboardAlphabet sSpriteSheets sSpritePalettes sCompressedSpriteSheets sAlphabetKeyboardColumnOffsets sOamData_TriangleCursor sSpriteTemplate_TriangleCursor sOamData_RectangleCursor sAnim_RectangleCursor_OnGroup sAnim_RectangleCursor_OnButton sAnim_RectangleCursor_OnOthers sAnim_RectangleCursor_OnLetter sAnims_RectangleCursor sSpriteTemplate_RectangleCursor sOamData_ModeWindow sAnim_ModeWindow_Hidden sAnim_ModeWindow_ToGroup sAnim_ModeWindow_ToAlphabet sAnim_ModeWindow_ToHidden sAnim_ModeWindow_Transition sAnims_ModeWindow sSpriteTemplate_ModeWindow sOamData_ButtonWindow sSpriteTemplate_ButtonWindow sOamData_StartSelectButton sOamData_ScrollIndicator sAnim_Frame0 sAnim_Frame1 sAnims_TwoFrame sSpriteTemplate_StartSelectButton sSpriteTemplate_ScrollIndicator sFooterOptionXOffsets sFooterTextOptions gEasyChatGroup_Pokemon gEasyChatWord_IChooseYou gEasyChatWord_Gotcha gEasyChatWord_Trade gEasyChatWord_Sapphire gEasyChatWord_Evolve gEasyChatWord_Encyclopedia gEasyChatWord_Nature gEasyChatWord_Center gEasyChatWord_Egg gEasyChatWord_Link gEasyChatWord_SpAbility gEasyChatWord_Trainer gEasyChatWord_Version gEasyChatWord_Pokenav gEasyChatWord_Pokemon gEasyChatWord_Get gEasyChatWord_Pokedex gEasyChatWord_Ruby gEasyChatWord_Level gEasyChatWord_Red gEasyChatWord_Green gEasyChatWord_Bag gEasyChatWord_Flame gEasyChatWord_Gold gEasyChatWord_Leaf gEasyChatWord_Silver gEasyChatWord_Emerald gEasyChatGroup_Trainer gEasyChatWord_Dark gEasyChatWord_Stench gEasyChatWord_ThickFat gEasyChatWord_RainDish gEasyChatWord_Drizzle gEasyChatWord_ArenaTrap gEasyChatWord_Intimidate gEasyChatWord_RockHead gEasyChatWord_Color gEasyChatWord_AltColor gEasyChatWord_Rock gEasyChatWord_Beautiful gEasyChatWord_Beauty gEasyChatWord_AirLock gEasyChatWord_Psychic gEasyChatWord_HyperCutter gEasyChatWord_Fighting gEasyChatWord_ShadowTag gEasyChatWord_Smart gEasyChatWord_Smartness gEasyChatWord_SpeedBoost gEasyChatWord_Cool gEasyChatWord_Coolness gEasyChatWord_BattleArmor gEasyChatWord_Cute gEasyChatWord_Cuteness gEasyChatWord_Sturdy gEasyChatWord_SuctionCups gEasyChatWord_Grass gEasyChatWord_ClearBody gEasyChatWord_Torrent gEasyChatWord_Ghost gEasyChatWord_Ice gEasyChatWord_Guts gEasyChatWord_RoughSkin gEasyChatWord_ShellArmor gEasyChatWord_NaturalCure gEasyChatWord_Damp gEasyChatWord_Ground gEasyChatWord_Limber gEasyChatWord_MagnetPull gEasyChatWord_WhiteSmoke gEasyChatWord_Synchronize gEasyChatWord_Overgrow gEasyChatWord_SwiftSwim gEasyChatWord_SandStream gEasyChatWord_SandVeil gEasyChatWord_KeenEye gEasyChatWord_InnerFocus gEasyChatWord_Static gEasyChatWord_Type gEasyChatWord_Tough gEasyChatWord_Toughness gEasyChatWord_ShedSkin gEasyChatWord_HugePower gEasyChatWord_VoltAbsorb gEasyChatWord_WaterAbsorb gEasyChatWord_Electric gEasyChatWord_Forecast gEasyChatWord_SereneGrace gEasyChatWord_Poison gEasyChatWord_PoisonPoint gEasyChatWord_Dragon gEasyChatWord_Trace gEasyChatWord_Oblivious gEasyChatWord_Truant gEasyChatWord_RunAway gEasyChatWord_StickyHold gEasyChatWord_CloudNine gEasyChatWord_Normal gEasyChatWord_Steel gEasyChatWord_Illuminate gEasyChatWord_EarlyBird gEasyChatWord_Hustle gEasyChatWord_Shine gEasyChatWord_Flying gEasyChatWord_Drought gEasyChatWord_Lightningrod gEasyChatWord_Compoundeyes gEasyChatWord_MarvelScale gEasyChatWord_WonderGuard gEasyChatWord_Insomnia gEasyChatWord_Levitate gEasyChatWord_Plus gEasyChatWord_Pressure gEasyChatWord_LiquidOoze gEasyChatWord_ColorChange gEasyChatWord_Soundproof gEasyChatWord_EffectSpore gEasyChatWord_Pkrs gEasyChatWord_Fire gEasyChatWord_FlameBody gEasyChatWord_Minus gEasyChatWord_OwnTempo gEasyChatWord_MagmaArmor gEasyChatWord_Water gEasyChatWord_WaterVeil gEasyChatWord_Bug gEasyChatWord_Swarm gEasyChatWord_CuteCharm gEasyChatWord_Immunity gEasyChatWord_Blaze gEasyChatWord_Pickup gEasyChatWord_Pattern gEasyChatWord_FlashFire gEasyChatWord_VitalSpirit gEasyChatWord_Chlorophyll gEasyChatWord_PurePower gEasyChatWord_ShieldDust gEasyChatGroup_Status gEasyChatWord_MatchUp gEasyChatWord_Go gEasyChatWord_No1 gEasyChatWord_Decide gEasyChatWord_LetMeWin gEasyChatWord_Wins gEasyChatWord_Win gEasyChatWord_Won gEasyChatWord_IfIWin gEasyChatWord_WhenIWin gEasyChatWord_CantWin gEasyChatWord_CanWin gEasyChatWord_NoMatch gEasyChatWord_Spirit gEasyChatWord_Decided gEasyChatWord_TrumpCard gEasyChatWord_TakeThat gEasyChatWord_ComeOn gEasyChatWord_Attack gEasyChatWord_Surrender gEasyChatWord_Gutsy gEasyChatWord_Talent gEasyChatWord_Strategy gEasyChatWord_Smite gEasyChatWord_Match gEasyChatWord_Victory gEasyChatWord_Offensive gEasyChatWord_Sense gEasyChatWord_Versus gEasyChatWord_Fights gEasyChatWord_Power gEasyChatWord_Challenge gEasyChatWord_Strong gEasyChatWord_TooStrong gEasyChatWord_GoEasy gEasyChatWord_Foe gEasyChatWord_Genius gEasyChatWord_Legend gEasyChatWord_Escape gEasyChatWord_Aim gEasyChatWord_Battle gEasyChatWord_Fight gEasyChatWord_Resuscitate gEasyChatWord_Points gEasyChatWord_Serious gEasyChatWord_GiveUp gEasyChatWord_Loss gEasyChatWord_IfILose gEasyChatWord_Lost gEasyChatWord_Lose gEasyChatWord_Guard gEasyChatWord_Partner gEasyChatWord_Reject gEasyChatWord_Accept gEasyChatWord_Invincible gEasyChatWord_Received gEasyChatWord_Easy gEasyChatWord_Weak gEasyChatWord_TooWeak gEasyChatWord_Pushover gEasyChatWord_Leader gEasyChatWord_Rule gEasyChatWord_Move gEasyChatGroup_Battle gEasyChatWord_Thanks gEasyChatWord_Yes gEasyChatWord_HereGoes gEasyChatWord_HereICome gEasyChatWord_HereItIs gEasyChatWord_Yeah gEasyChatWord_Welcome gEasyChatWord_Oi gEasyChatWord_HowDo gEasyChatWord_Congrats gEasyChatWord_GiveMe gEasyChatWord_Sorry gEasyChatWord_Apologize gEasyChatWord_Forgive gEasyChatWord_HeyThere gEasyChatWord_Hello gEasyChatWord_GoodBye gEasyChatWord_ThankYou gEasyChatWord_IveArrived gEasyChatWord_Pardon gEasyChatWord_Excuse gEasyChatWord_SeeYa gEasyChatWord_ExcuseMe gEasyChatWord_WellThen gEasyChatWord_GoAhead gEasyChatWord_Appreciate gEasyChatWord_HeyQues gEasyChatWord_WhatsUpQues gEasyChatWord_HuhQues gEasyChatWord_No gEasyChatWord_Hi gEasyChatWord_YeahYeah gEasyChatWord_ByeBye gEasyChatWord_MeetYou gEasyChatWord_Hey gEasyChatWord_Smell gEasyChatWord_Listening gEasyChatWord_HooHah gEasyChatWord_Yahoo gEasyChatWord_Yo gEasyChatWord_ComeOver gEasyChatWord_CountOn gEasyChatGroup_Greetings gEasyChatWord_Opponent gEasyChatWord_I gEasyChatWord_You gEasyChatWord_Yours gEasyChatWord_Son gEasyChatWord_Your gEasyChatWord_Youre gEasyChatWord_Youve gEasyChatWord_Mother gEasyChatWord_Grandfather gEasyChatWord_Uncle gEasyChatWord_Father gEasyChatWord_Boy gEasyChatWord_Adult gEasyChatWord_Brother gEasyChatWord_Sister gEasyChatWord_Grandmother gEasyChatWord_Aunt gEasyChatWord_Parent gEasyChatWord_Man gEasyChatWord_Me gEasyChatWord_Girl gEasyChatWord_Babe gEasyChatWord_Family gEasyChatWord_Her gEasyChatWord_Him gEasyChatWord_He gEasyChatWord_Place gEasyChatWord_Daughter gEasyChatWord_His gEasyChatWord_Hes gEasyChatWord_Arent gEasyChatWord_Siblings gEasyChatWord_Kid gEasyChatWord_Children gEasyChatWord_Mr gEasyChatWord_Mrs gEasyChatWord_Myself gEasyChatWord_IWas gEasyChatWord_ToMe gEasyChatWord_My gEasyChatWord_IAm gEasyChatWord_Ive gEasyChatWord_Who gEasyChatWord_Someone gEasyChatWord_WhoWas gEasyChatWord_ToWhom gEasyChatWord_Whose gEasyChatWord_WhoIs gEasyChatWord_Its gEasyChatWord_Lady gEasyChatWord_Friend gEasyChatWord_Ally gEasyChatWord_Person gEasyChatWord_Dude gEasyChatWord_They gEasyChatWord_TheyWere gEasyChatWord_ToThem gEasyChatWord_Their gEasyChatWord_Theyre gEasyChatWord_Theyve gEasyChatWord_We gEasyChatWord_Been gEasyChatWord_ToUs gEasyChatWord_Our gEasyChatWord_WeRe gEasyChatWord_Rival gEasyChatWord_Weve gEasyChatWord_Woman gEasyChatWord_She gEasyChatWord_SheWas gEasyChatWord_ToHer gEasyChatWord_Hers gEasyChatWord_SheIs gEasyChatWord_Some gEasyChatGroup_People gEasyChatWord_Excl gEasyChatWord_ExclExcl gEasyChatWord_QuesExcl gEasyChatWord_Ques gEasyChatWord_Ellipsis gEasyChatWord_EllipsisExcl gEasyChatWord_EllipsisEllipsisEllipsis gEasyChatWord_Dash gEasyChatWord_DashDashDash gEasyChatWord_UhOh gEasyChatWord_Waaah gEasyChatWord_Ahaha gEasyChatWord_OhQues gEasyChatWord_Nope gEasyChatWord_Urgh gEasyChatWord_Hmm gEasyChatWord_Whoah gEasyChatWord_WroooaarExcl gEasyChatWord_Wow gEasyChatWord_Giggle gEasyChatWord_Sigh gEasyChatWord_Unbelievable gEasyChatWord_Cries gEasyChatWord_Agree gEasyChatWord_EhQues gEasyChatWord_Cry gEasyChatWord_Ehehe gEasyChatWord_OiOiOi gEasyChatWord_OhYeah gEasyChatWord_Oh gEasyChatWord_Oops gEasyChatWord_Shocked gEasyChatWord_Eek gEasyChatWord_Graaah gEasyChatWord_Gwahahaha gEasyChatWord_Way gEasyChatWord_Tch gEasyChatWord_Hehe gEasyChatWord_Hah gEasyChatWord_Yup gEasyChatWord_Hahaha gEasyChatWord_Aiyeeh gEasyChatWord_Hiyah gEasyChatWord_Fufufu gEasyChatWord_Lol gEasyChatWord_Snort gEasyChatWord_Humph gEasyChatWord_Hehehe gEasyChatWord_Heh gEasyChatWord_Hohoho gEasyChatWord_UhHuh gEasyChatWord_OhDear gEasyChatWord_Arrgh gEasyChatWord_Mufufu gEasyChatWord_Mmm gEasyChatWord_OhKay gEasyChatWord_Okay gEasyChatWord_Lalala gEasyChatWord_Yay gEasyChatWord_Aww gEasyChatWord_Wowee gEasyChatWord_Gwah gEasyChatWord_Wahahaha gEasyChatGroup_Voices gEasyChatWord_Listen gEasyChatWord_NotVery gEasyChatWord_Mean gEasyChatWord_Lie gEasyChatWord_Lay gEasyChatWord_Recommend gEasyChatWord_Nitwit gEasyChatWord_Quite gEasyChatWord_From gEasyChatWord_Feeling gEasyChatWord_But gEasyChatWord_However gEasyChatWord_Case gEasyChatWord_The gEasyChatWord_Miss gEasyChatWord_How gEasyChatWord_Hit gEasyChatWord_Enough gEasyChatWord_ALot gEasyChatWord_ALittle gEasyChatWord_Absolutely gEasyChatWord_And gEasyChatWord_Only gEasyChatWord_Around gEasyChatWord_Probably gEasyChatWord_If gEasyChatWord_Very gEasyChatWord_ATinyBit gEasyChatWord_Wild gEasyChatWord_Thats gEasyChatWord_Just gEasyChatWord_EvenSo gEasyChatWord_MustBe gEasyChatWord_Naturally gEasyChatWord_ForNow gEasyChatWord_Understood gEasyChatWord_Joking gEasyChatWord_Ready gEasyChatWord_Something gEasyChatWord_Somehow gEasyChatWord_Although gEasyChatWord_Also gEasyChatWord_Perfect gEasyChatWord_AsMuchAs gEasyChatWord_Really gEasyChatWord_Truly gEasyChatWord_Seriously gEasyChatWord_Totally gEasyChatWord_Until gEasyChatWord_AsIf gEasyChatWord_Mood gEasyChatWord_Rather gEasyChatWord_Awfully gEasyChatWord_Mode gEasyChatWord_More gEasyChatWord_TooLate gEasyChatWord_Finally gEasyChatWord_Any gEasyChatWord_Instead gEasyChatWord_Fantastic gEasyChatGroup_Speech gEasyChatWord_Will gEasyChatWord_WillBeHere gEasyChatWord_Or gEasyChatWord_Times gEasyChatWord_Wonder gEasyChatWord_IsItQues gEasyChatWord_Be gEasyChatWord_Gimme gEasyChatWord_Could gEasyChatWord_LikelyTo gEasyChatWord_Would gEasyChatWord_Is gEasyChatWord_IsntItQues gEasyChatWord_Lets gEasyChatWord_Other gEasyChatWord_Are gEasyChatWord_Was gEasyChatWord_Were gEasyChatWord_Those gEasyChatWord_Isnt gEasyChatWord_Wont gEasyChatWord_Cant gEasyChatWord_Can gEasyChatWord_Dont gEasyChatWord_Do gEasyChatWord_Does gEasyChatWord_Whom gEasyChatWord_Which gEasyChatWord_Wasnt gEasyChatWord_Werent gEasyChatWord_Have gEasyChatWord_Havent gEasyChatWord_A gEasyChatWord_An gEasyChatWord_Not gEasyChatWord_There gEasyChatWord_OkQues gEasyChatWord_So gEasyChatWord_Maybe gEasyChatWord_About gEasyChatWord_Over gEasyChatWord_It gEasyChatWord_All gEasyChatWord_For gEasyChatWord_On gEasyChatWord_Off gEasyChatWord_As gEasyChatWord_To gEasyChatWord_With gEasyChatWord_Better gEasyChatWord_Ever gEasyChatWord_Since gEasyChatWord_Of gEasyChatWord_BelongsTo gEasyChatWord_At gEasyChatWord_In gEasyChatWord_Out gEasyChatWord_Too gEasyChatWord_Like gEasyChatWord_Did gEasyChatWord_Didnt gEasyChatWord_Doesnt gEasyChatWord_Without gEasyChatWord_After gEasyChatWord_Before gEasyChatWord_While gEasyChatWord_Than gEasyChatWord_Once gEasyChatWord_Anywhere gEasyChatGroup_Endings gEasyChatWord_Meet gEasyChatWord_Play gEasyChatWord_Hurried gEasyChatWord_Goes gEasyChatWord_Giddy gEasyChatWord_Happy gEasyChatWord_Happiness gEasyChatWord_Excite gEasyChatWord_Important gEasyChatWord_Funny gEasyChatWord_Got gEasyChatWord_GoHome gEasyChatWord_Disappointed gEasyChatWord_Disappoints gEasyChatWord_Sad gEasyChatWord_Try gEasyChatWord_Tries gEasyChatWord_Hears gEasyChatWord_Think gEasyChatWord_Hear gEasyChatWord_Wants gEasyChatWord_Misheard gEasyChatWord_Dislike gEasyChatWord_Angry gEasyChatWord_Anger gEasyChatWord_Scary gEasyChatWord_Lonesome gEasyChatWord_Disappoint gEasyChatWord_Joy gEasyChatWord_Gets gEasyChatWord_Never gEasyChatWord_Darn gEasyChatWord_Downcast gEasyChatWord_Incredible gEasyChatWord_Likes gEasyChatWord_Dislikes gEasyChatWord_Boring gEasyChatWord_Care gEasyChatWord_Cares gEasyChatWord_AllRight gEasyChatWord_Adore gEasyChatWord_Disaster gEasyChatWord_Enjoy gEasyChatWord_Enjoys gEasyChatWord_Eat gEasyChatWord_Lacking gEasyChatWord_Bad gEasyChatWord_Hard gEasyChatWord_Terrible gEasyChatWord_Should gEasyChatWord_Nice gEasyChatWord_Drink gEasyChatWord_Surprise gEasyChatWord_Fear gEasyChatWord_Want gEasyChatWord_Wait gEasyChatWord_Satisfied gEasyChatWord_See gEasyChatWord_Rare gEasyChatWord_Negative gEasyChatWord_Done gEasyChatWord_Danger gEasyChatWord_Defeated gEasyChatWord_Beat gEasyChatWord_Great gEasyChatWord_Romantic gEasyChatWord_Question gEasyChatWord_Understand gEasyChatWord_Understands gEasyChatGroup_Feelings gEasyChatWord_Hot gEasyChatWord_Exists gEasyChatWord_Excess gEasyChatWord_Approved gEasyChatWord_Has gEasyChatWord_Good gEasyChatWord_Less gEasyChatWord_Momentum gEasyChatWord_Going gEasyChatWord_Weird gEasyChatWord_Busy gEasyChatWord_Together gEasyChatWord_Full gEasyChatWord_Absent gEasyChatWord_Being gEasyChatWord_Need gEasyChatWord_Tasty gEasyChatWord_Skilled gEasyChatWord_Noisy gEasyChatWord_Big gEasyChatWord_Late gEasyChatWord_Close gEasyChatWord_Docile gEasyChatWord_Amusing gEasyChatWord_Entertaining gEasyChatWord_Perfection gEasyChatWord_Pretty gEasyChatWord_Healthy gEasyChatWord_Excellent gEasyChatWord_UpsideDown gEasyChatWord_Cold gEasyChatWord_Refreshing gEasyChatWord_Unavoidable gEasyChatWord_Much gEasyChatWord_Overwhelming gEasyChatWord_Fabulous gEasyChatWord_Else gEasyChatWord_Expensive gEasyChatWord_Correct gEasyChatWord_Impossible gEasyChatWord_Small gEasyChatWord_Different gEasyChatWord_Tired gEasyChatWord_Skill gEasyChatWord_Top gEasyChatWord_NonStop gEasyChatWord_Preposterous gEasyChatWord_None gEasyChatWord_Nothing gEasyChatWord_Natural gEasyChatWord_Becomes gEasyChatWord_Lukewarm gEasyChatWord_Fast gEasyChatWord_Low gEasyChatWord_Awful gEasyChatWord_Alone gEasyChatWord_Bored gEasyChatWord_Secret gEasyChatWord_Mystery gEasyChatWord_Lacks gEasyChatWord_Best gEasyChatWord_Lousy gEasyChatWord_Mistake gEasyChatWord_Kind gEasyChatWord_Well gEasyChatWord_Weakened gEasyChatWord_Simple gEasyChatWord_Seems gEasyChatWord_Badly gEasyChatGroup_Conditions gEasyChatWord_Meets gEasyChatWord_Concede gEasyChatWord_Give gEasyChatWord_Gives gEasyChatWord_Played gEasyChatWord_Plays gEasyChatWord_Collect gEasyChatWord_Walking gEasyChatWord_Walks gEasyChatWord_Says gEasyChatWord_Went gEasyChatWord_Said gEasyChatWord_WakeUp gEasyChatWord_WakesUp gEasyChatWord_Angers gEasyChatWord_Teach gEasyChatWord_Teaches gEasyChatWord_Please gEasyChatWord_Learn gEasyChatWord_Change gEasyChatWord_Story gEasyChatWord_Trust gEasyChatWord_Lavish gEasyChatWord_Listens gEasyChatWord_Hearing gEasyChatWord_Trains gEasyChatWord_Choose gEasyChatWord_Come gEasyChatWord_Came gEasyChatWord_Search gEasyChatWord_Make gEasyChatWord_Cause gEasyChatWord_Know gEasyChatWord_Knows gEasyChatWord_Refuse gEasyChatWord_Stores gEasyChatWord_Brag gEasyChatWord_Ignorant gEasyChatWord_Thinks gEasyChatWord_Believe gEasyChatWord_Slide gEasyChatWord_Eats gEasyChatWord_Use gEasyChatWord_Uses gEasyChatWord_Using gEasyChatWord_Couldnt gEasyChatWord_Capable gEasyChatWord_Disappear gEasyChatWord_Appear gEasyChatWord_Throw gEasyChatWord_Worry gEasyChatWord_Slept gEasyChatWord_Sleep gEasyChatWord_Release gEasyChatWord_Drinks gEasyChatWord_Runs gEasyChatWord_Run gEasyChatWord_Works gEasyChatWord_Working gEasyChatWord_Talking gEasyChatWord_Talk gEasyChatWord_Sink gEasyChatWord_Smack gEasyChatWord_Pretend gEasyChatWord_Praise gEasyChatWord_Overdo gEasyChatWord_Show gEasyChatWord_Looks gEasyChatWord_Sees gEasyChatWord_Seek gEasyChatWord_Own gEasyChatWord_Take gEasyChatWord_Allow gEasyChatWord_Forget gEasyChatWord_Forgets gEasyChatWord_Appears gEasyChatWord_Faint gEasyChatWord_Fainted gEasyChatGroup_Actions gEasyChatWord_Chores gEasyChatWord_Home gEasyChatWord_Money gEasyChatWord_Allowance gEasyChatWord_Bath gEasyChatWord_Conversation gEasyChatWord_School gEasyChatWord_Commemorate gEasyChatWord_Habit gEasyChatWord_Group gEasyChatWord_Word gEasyChatWord_Store gEasyChatWord_Service gEasyChatWord_Work gEasyChatWord_System gEasyChatWord_Train gEasyChatWord_Class gEasyChatWord_Lessons gEasyChatWord_Information gEasyChatWord_Living gEasyChatWord_Teacher gEasyChatWord_Tournament gEasyChatWord_Letter gEasyChatWord_Event gEasyChatWord_Digital gEasyChatWord_Test gEasyChatWord_DeptStore gEasyChatWord_Television gEasyChatWord_Phone gEasyChatWord_Item gEasyChatWord_Name gEasyChatWord_News gEasyChatWord_Popular gEasyChatWord_Party gEasyChatWord_Study gEasyChatWord_Machine gEasyChatWord_Mail gEasyChatWord_Message gEasyChatWord_Promise gEasyChatWord_Dream gEasyChatWord_Kindergarten gEasyChatWord_Life gEasyChatWord_Radio gEasyChatWord_Rental gEasyChatWord_World gEasyChatGroup_Lifestyle gEasyChatWord_Idol gEasyChatWord_Anime gEasyChatWord_Song gEasyChatWord_Movie gEasyChatWord_Sweets gEasyChatWord_Chat gEasyChatWord_ChildsPlay gEasyChatWord_Toys gEasyChatWord_Music gEasyChatWord_Cards gEasyChatWord_Shopping gEasyChatWord_Camera gEasyChatWord_Viewing gEasyChatWord_Spectator gEasyChatWord_Gourmet gEasyChatWord_Game gEasyChatWord_Rpg gEasyChatWord_Collection gEasyChatWord_Complete gEasyChatWord_Magazine gEasyChatWord_Walk gEasyChatWord_Bike gEasyChatWord_Hobby gEasyChatWord_Sports gEasyChatWord_Software gEasyChatWord_Songs gEasyChatWord_Diet gEasyChatWord_Treasure gEasyChatWord_Travel gEasyChatWord_Dance gEasyChatWord_Channel gEasyChatWord_Making gEasyChatWord_Fishing gEasyChatWord_Date gEasyChatWord_Design gEasyChatWord_Locomotive gEasyChatWord_PlushDoll gEasyChatWord_Pc gEasyChatWord_Flowers gEasyChatWord_Hero gEasyChatWord_Nap gEasyChatWord_Heroine gEasyChatWord_Fashion gEasyChatWord_Adventure gEasyChatWord_Board gEasyChatWord_Ball gEasyChatWord_Book gEasyChatWord_Festival gEasyChatWord_Comics gEasyChatWord_Holiday gEasyChatWord_Plans gEasyChatWord_Trendy gEasyChatWord_Vacation gEasyChatWord_Look gEasyChatGroup_Hobbies gEasyChatWord_Fall gEasyChatWord_Morning gEasyChatWord_Tomorrow gEasyChatWord_Last gEasyChatWord_Day gEasyChatWord_Sometime gEasyChatWord_Always gEasyChatWord_Current gEasyChatWord_Forever gEasyChatWord_Days gEasyChatWord_End gEasyChatWord_Tuesday gEasyChatWord_Yesterday gEasyChatWord_Today gEasyChatWord_Friday gEasyChatWord_Monday gEasyChatWord_Later gEasyChatWord_Earlier gEasyChatWord_Another gEasyChatWord_Time gEasyChatWord_Finish gEasyChatWord_Wednesday gEasyChatWord_Soon gEasyChatWord_Start gEasyChatWord_Month gEasyChatWord_Stop gEasyChatWord_Now gEasyChatWord_Final gEasyChatWord_Next gEasyChatWord_Age gEasyChatWord_Saturday gEasyChatWord_Summer gEasyChatWord_Sunday gEasyChatWord_Beginning gEasyChatWord_Spring gEasyChatWord_Daytime gEasyChatWord_Winter gEasyChatWord_Daily gEasyChatWord_Olden gEasyChatWord_Almost gEasyChatWord_Nearly gEasyChatWord_Thursday gEasyChatWord_Nighttime gEasyChatWord_Night gEasyChatWord_Week gEasyChatGroup_Time gEasyChatWord_Highs gEasyChatWord_Lows gEasyChatWord_Um gEasyChatWord_Rear gEasyChatWord_Things gEasyChatWord_Thing gEasyChatWord_Below gEasyChatWord_Above gEasyChatWord_Back gEasyChatWord_High gEasyChatWord_Here gEasyChatWord_Inside gEasyChatWord_Outside gEasyChatWord_Beside gEasyChatWord_ThisIsItExcl gEasyChatWord_This gEasyChatWord_Every gEasyChatWord_These gEasyChatWord_TheseWere gEasyChatWord_Down gEasyChatWord_That gEasyChatWord_ThoseAre gEasyChatWord_ThoseWere gEasyChatWord_ThatsItExcl gEasyChatWord_Am gEasyChatWord_ThatWas gEasyChatWord_Front gEasyChatWord_Up gEasyChatWord_Choice gEasyChatWord_Far gEasyChatWord_Away gEasyChatWord_Near gEasyChatWord_Where gEasyChatWord_When gEasyChatWord_What gEasyChatWord_Deep gEasyChatWord_Shallow gEasyChatWord_Why gEasyChatWord_Confused gEasyChatWord_Opposite gEasyChatWord_Left gEasyChatWord_Right gEasyChatGroup_Misc gEasyChatWord_Wandering gEasyChatWord_Rickety gEasyChatWord_RockSolid gEasyChatWord_Hungry gEasyChatWord_Tight gEasyChatWord_Ticklish gEasyChatWord_Twirling gEasyChatWord_Spiraling gEasyChatWord_Thirsty gEasyChatWord_Lolling gEasyChatWord_Silky gEasyChatWord_Sadly gEasyChatWord_Hopeless gEasyChatWord_Useless gEasyChatWord_Drooling gEasyChatWord_Exciting gEasyChatWord_Thick gEasyChatWord_Smooth gEasyChatWord_Slimy gEasyChatWord_Thin gEasyChatWord_Break gEasyChatWord_Voracious gEasyChatWord_Scatter gEasyChatWord_Awesome gEasyChatWord_Wimpy gEasyChatWord_Wobbly gEasyChatWord_Shaky gEasyChatWord_Ripped gEasyChatWord_Shredded gEasyChatWord_Increasing gEasyChatWord_Yet gEasyChatWord_Destroyed gEasyChatWord_Fiery gEasyChatWord_LoveyDovey gEasyChatWord_Happily gEasyChatWord_Anticipation gEasyChatGroup_Adjectives gEasyChatWord_Appeal gEasyChatWord_Events gEasyChatWord_StayAtHome gEasyChatWord_Berry gEasyChatWord_Contest gEasyChatWord_Mc gEasyChatWord_Judge gEasyChatWord_Super gEasyChatWord_Stage gEasyChatWord_HallOfFame gEasyChatWord_Evolution gEasyChatWord_Hyper gEasyChatWord_BattleTower gEasyChatWord_Leaders gEasyChatWord_BattleRoom gEasyChatWord_Hidden gEasyChatWord_SecretBase gEasyChatWord_Blend gEasyChatWord_POKEBLOCK gEasyChatWord_Master gEasyChatWord_Rank gEasyChatWord_Ribbon gEasyChatWord_Crush gEasyChatWord_Direct gEasyChatWord_Tower gEasyChatWord_Union gEasyChatWord_Room gEasyChatWord_Wireless gEasyChatWord_Frontier gEasyChatGroup_Events gEasyChatGroup_Move1 gEasyChatGroup_Move2 gEasyChatWord_KthxBye gEasyChatWord_YesSirExcl gEasyChatWord_AvantGarde gEasyChatWord_Couple gEasyChatWord_MuchObliged gEasyChatWord_YeehawExcl gEasyChatWord_Mega gEasyChatWord_1HitKOExcl gEasyChatWord_Destiny gEasyChatWord_Cancel gEasyChatWord_New gEasyChatWord_Flatten gEasyChatWord_Kidding gEasyChatWord_Loser gEasyChatWord_Losing gEasyChatWord_Happening gEasyChatWord_HipAnd gEasyChatWord_Shake gEasyChatWord_Shady gEasyChatWord_Upbeat gEasyChatWord_Modern gEasyChatWord_SmellYa gEasyChatWord_Bang gEasyChatWord_Knockout gEasyChatWord_Hassle gEasyChatWord_Winner gEasyChatWord_Fever gEasyChatWord_Wannabe gEasyChatWord_Baby gEasyChatWord_Heart gEasyChatWord_Old gEasyChatWord_Young gEasyChatWord_Ugly gEasyChatGroup_TrendySaying gEasyChatGroup_Pokemon2 gEasyChatGroups gEasyChatWordsByLetter_Others gEasyChatWordsByLetter_A gEasyChatWordsByLetter_B gEasyChatWordsByLetter_C gEasyChatWordsByLetter_D gEasyChatWordsByLetter_E gEasyChatWordsByLetter_F gEasyChatWordsByLetter_G gEasyChatWordsByLetter_H gEasyChatWordsByLetter_I gEasyChatWordsByLetter_J gEasyChatWordsByLetter_K gEasyChatWordsByLetter_L gEasyChatWordsByLetter_M gEasyChatWordsByLetter_N gEasyChatWordsByLetter_O gEasyChatWordsByLetter_P gEasyChatWordsByLetter_Q gEasyChatWordsByLetter_R gEasyChatWordsByLetter_S gEasyChatWordsByLetter_T gEasyChatWordsByLetter_U gEasyChatWordsByLetter_V gEasyChatWordsByLetter_W gEasyChatWordsByLetter_X gEasyChatWordsByLetter_Y gEasyChatWordsByLetter_Z gEasyChatWordsByLetter_UnusedJapaneseHi gEasyChatWordsByLetter_UnusedJapaneseFu gEasyChatWordsByLetter_UnusedJapaneseHe gEasyChatWordsByLetter_UnusedJapaneseHo gEasyChatWordsByLetter_UnusedJapaneseMa gEasyChatWordsByLetter_UnusedJapaneseMi gEasyChatWordsByLetter_UnusedJapaneseMu gEasyChatWordsByLetter_UnusedJapaneseMe gEasyChatWordsByLetter_UnusedJapaneseMo gEasyChatWordsByLetter_UnusedJapaneseYa gEasyChatWordsByLetter_UnusedJapaneseYu gEasyChatWordsByLetter_UnusedJapaneseYo gEasyChatWordsByLetter_UnusedJapaneseRa gEasyChatWordsByLetter_UnusedJapaneseRi gEasyChatWordsByLetter_UnusedJapaneseRu gEasyChatWordsByLetter_UnusedJapaneseRe gEasyChatWordsByLetter_UnusedJapaneseRo gEasyChatWordsByLetter_UnusedJapaneseWa gEasyChatWordsByLetterPointers sEasyChatGroupNamePointers sDefaultProfileWords sDefaultBattleStartWords sDefaultBattleWonWords sDefaultBattleLostWords sRestrictedWordSpecies

/// `__typeof__(sQuizLadyEasyChatScreens[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sQuizLadyEasyChatScreens_0_t {
    pub funcId: u16,
    pub callback: Option<fn()>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sQuizLadyEasyChatScreens_0_t {}

unsafe impl Sync for sQuizLadyEasyChatScreens_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<sQuizLadyEasyChatScreens_0_t>() == 8);
    assert!(offset_of!(sQuizLadyEasyChatScreens_0_t, funcId) == 0);
    assert!(offset_of!(sQuizLadyEasyChatScreens_0_t, callback) == 4);
};

const ECFUNC_CLOSE_KEYBOARD: i32 = 10;
const ECFUNC_CLOSE_PROMPT: u16 = 7;
const ECFUNC_CLOSE_PROMPT_AFTER_DELETE: u16 = 8;
const ECFUNC_CLOSE_WORD_SELECT: i32 = 12;
const ECFUNC_EXIT: u16 = 24;
const ECFUNC_GROUP_NAMES_SCROLL_DOWN: i32 = 16;
const ECFUNC_GROUP_NAMES_SCROLL_UP: i32 = 17;
const ECFUNC_MSG_CANT_DELETE_LYRICS: i32 = 32;
const ECFUNC_MSG_CANT_EXIT: u16 = 34;
const ECFUNC_MSG_COMBINE_TWO_WORDS: u16 = 33;
const ECFUNC_MSG_CREATE_QUIZ: u16 = 29;
const ECFUNC_MSG_SELECT_ANSWER: u16 = 30;
const ECFUNC_MSG_SONG_TOO_SHORT: u16 = 31;
const ECFUNC_NONE: u16 = 0;
const ECFUNC_OPEN_KEYBOARD: u16 = 9;
const ECFUNC_OPEN_WORD_SELECT: i32 = 11;
const ECFUNC_PROMPT_CONFIRM: u16 = 6;
const ECFUNC_PROMPT_CONFIRM_LYRICS: i32 = 13;
const ECFUNC_PROMPT_DELETE_ALL: i32 = 4;
const ECFUNC_PROMPT_EXIT: u16 = 5;
const ECFUNC_QUIZ_ANSWER: u16 = 26;
const ECFUNC_QUIZ_QUESTION: i32 = 25;
const ECFUNC_REPRINT_PHRASE: i32 = 1;
const ECFUNC_RETURN_TO_KEYBOARD: u16 = 14;
const ECFUNC_SET_QUIZ_ANSWER: i32 = 28;
const ECFUNC_SET_QUIZ_QUESTION: i32 = 27;
const ECFUNC_SWITCH_KEYBOARD_MODE: i32 = 23;
const ECFUNC_UPDATE_KEYBOARD_CURSOR: i32 = 15;
const ECFUNC_UPDATE_MAIN_CURSOR: u16 = 2;
const ECFUNC_UPDATE_MAIN_CURSOR_ON_BUTTONS: u16 = 3;
const ECFUNC_UPDATE_WORD_SELECT_CURSOR: u16 = 18;
const ECFUNC_WORD_SELECT_PAGE_DOWN: u16 = 22;
const ECFUNC_WORD_SELECT_PAGE_UP: u16 = 21;
const ECFUNC_WORD_SELECT_SCROLL_DOWN: u16 = 20;
const ECFUNC_WORD_SELECT_SCROLL_UP: u16 = 19;
const FOOTER_ANSWER: u8 = 2;
const FOOTER_NORMAL: i32 = 0;
const FOOTER_QUIZ: u8 = 1;
const FRAMEID_INTERVIEW_SHOW_PERSON: u8 = 4;
const FRAMEID_MAIL: u8 = 2;
const FRAMEID_QUIZ_QUESTION: i32 = 7;
const FRAMEID_QUIZ_SET_QUESTION: u8 = 8;
const FRAME_OFFSET_GREEN: u16 = 16384;
const FRAME_OFFSET_ORANGE: u16 = 4096;
const FRAME_TILE_BOTTOM_EDGE: i32 = 10;
const FRAME_TILE_BOTTOM_L_CORNER: i32 = 9;
const FRAME_TILE_BOTTOM_R_CORNER: i32 = 11;
const FRAME_TILE_L_EDGE: i32 = 5;
const FRAME_TILE_R_EDGE: i32 = 7;
const FRAME_TILE_TOP_EDGE: i32 = 2;
const FRAME_TILE_TOP_L_CORNER: i32 = 1;
const FRAME_TILE_TOP_R_CORNER: i32 = 3;
const FRAME_TILE_TRANSPARENT: i32 = 0;
const INPUTSTATE_CONFIRM_LYRICS_YES_NO: u8 = 10;
const INPUTSTATE_CONFIRM_WORDS_YES_NO: u8 = 6;
const INPUTSTATE_DELETE_ALL_YES_NO: u8 = 5;
const INPUTSTATE_EXIT_PROMPT: u8 = 4;
const INPUTSTATE_KEYBOARD: u8 = 2;
const INPUTSTATE_MAIN_SCREEN_BUTTONS: u8 = 1;
const INPUTSTATE_PHRASE: u8 = 0;
const INPUTSTATE_QUIZ_QUESTION: u8 = 7;
const INPUTSTATE_START_CONFIRM_LYRICS: u8 = 9;
const INPUTSTATE_WAIT_FOR_MSG: u8 = 8;
const INPUTSTATE_WORD_SELECT: u8 = 3;
const INPUT_DOWN: u32 = 3;
const INPUT_LEFT: u32 = 1;
const INPUT_RIGHT: u32 = 0;
const INPUT_SELECT: u32 = 5;
const INPUT_START: u32 = 4;
const INPUT_UP: u32 = 2;
const MAINSTATE_EXIT: i16 = 4;
const MAINSTATE_FADE_IN: i16 = 0;
const MAINSTATE_HANDLE_INPUT: i16 = 1;
const MAINSTATE_RUN_FUNC: i16 = 2;
const MAINSTATE_TO_QUIZ_LADY: i16 = 3;
const MAINSTATE_WAIT_FADE_IN: i16 = 5;
const MODEWINDOW_ANIM_TO_ALPHABET: u8 = 2;
const MODEWINDOW_ANIM_TO_GROUP: u8 = 1;
const MODEWINDOW_ANIM_TO_HIDDEN: u8 = 3;
const MODEWINDOW_ANIM_TRANSITION: u8 = 4;
const MSG_CANT_DELETE_LYRICS: u8 = 7;
const MSG_CANT_QUIT: u8 = 9;
const MSG_COMBINE_TWO_WORDS: u8 = 8;
const MSG_CONFIRM: u8 = 3;
const MSG_CONFIRM_DELETE: u8 = 1;
const MSG_CONFIRM_EXIT: u8 = 2;
const MSG_CREATE_QUIZ: u8 = 4;
const MSG_INSTRUCTIONS: u8 = 0;
const MSG_SELECT_ANSWER: u8 = 5;
const MSG_SONG_TOO_SHORT: u8 = 6;
const NUM_ALPHABET_COLUMNS: u8 = 7;
const NUM_ALPHABET_ROWS: u8 = 4;
const NUM_BUTTON_ROWS: i32 = 3;
const NUM_FOOTER_TYPES: i32 = 3;
const NUM_GROUP_NAME_COLUMNS: u16 = 2;
const NUM_GROUP_NAME_ROWS: i32 = 4;
const NUM_WORD_SELECT_COLUMNS: u16 = 2;
const NUM_WORD_SELECT_ROWS: u8 = 4;
const RECTCURSOR_ANIM_ON_BUTTON: u8 = 1;
const RECTCURSOR_ANIM_ON_GROUP: u8 = 0;
const RECTCURSOR_ANIM_ON_LETTER: i32 = 3;
const RECTCURSOR_ANIM_ON_OTHERS: i32 = 2;
const TASKIDX_EXIT_CALLBACK: u8 = 4;
const TASKIDX_WORDS: u8 = 2;
const TEXT_ALPHABET: u32 = 1;
const TEXT_GROUPS: u32 = 0;
const TEXT_WORD_SELECT: u32 = 2;
const WINANIM_CLOSE_KEYBOARD: i32 = 1;
const WINANIM_CLOSE_WORD_SELECT: i32 = 3;
const WINANIM_KEYBOARD_SWITCH_IN: i32 = 6;
const WINANIM_KEYBOARD_SWITCH_OUT: i32 = 5;
const WINANIM_OPEN_KEYBOARD: i32 = 0;
const WINANIM_OPEN_WORD_SELECT: i32 = 2;
const WINANIM_RETURN_TO_KEYBOARD: i32 = 4;
const WIN_INPUT_SELECT: u8 = 2;
const WIN_MSG: u8 = 1;
const WIN_TITLE: u8 = 0;

static gEasyChatGroups: Table<CArray<EasyChatGroup, 22>> =
    Table((&raw const crate::data::easy_chat::gEasyChatGroups).cast());
static gEasyChatWordsByLetterPointers: Table<CArray<EasyChatWordsByLetter, 45>> =
    Table((&raw const crate::data::easy_chat::gEasyChatWordsByLetterPointers).cast());
static sAlphabetGroupIdMap: Table<CArray<CArray<u8, 7>, 4>> =
    Table((&raw const crate::data::easy_chat::sAlphabetGroupIdMap).cast());
static sAlphabetKeyboardColumnOffsets: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::easy_chat::sAlphabetKeyboardColumnOffsets).cast());
static sBerryMasterWifePhrases: Table<CArray<CArray<u16, 2>, 5>> =
    Table((&raw const crate::data::easy_chat::sBerryMasterWifePhrases).cast());
static sCompressedSpriteSheets: Table<CArray<CompressedSpriteSheet, 4>> =
    Table((&raw const crate::data::easy_chat::sCompressedSpriteSheets).cast());
static sDefaultBattleLostWords: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::easy_chat::sDefaultBattleLostWords).cast());
static sDefaultBattleStartWords: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::easy_chat::sDefaultBattleStartWords).cast());
static sDefaultBattleWonWords: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::easy_chat::sDefaultBattleWonWords).cast());
static sDefaultProfileWords: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::easy_chat::sDefaultProfileWords).cast());
static sEasyChatBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::easy_chat::sEasyChatBgTemplates).cast());
static sEasyChatGroupNamePointers: Table<CArray<crate::global::Link<u8>, 22>> =
    Table((&raw const crate::data::easy_chat::sEasyChatGroupNamePointers).cast());
static sEasyChatKeyboardAlphabet: Table<CArray<crate::global::Link<u8>, 4>> =
    Table((&raw const crate::data::easy_chat::sEasyChatKeyboardAlphabet).cast());
static sEasyChatScreenTemplates: Table<CArray<EasyChatScreenTemplate, 21>> =
    Table((&raw const crate::data::easy_chat::sEasyChatScreenTemplates).cast());
static sEasyChatWindowTemplates: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::easy_chat::sEasyChatWindowTemplates).cast());
static sEasyChatYesNoWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::easy_chat::sEasyChatYesNoWindowTemplate).cast());
static sFooterOptionXOffsets: Table<CArray<CArray<u8, 4>, 3>> =
    Table((&raw const crate::data::easy_chat::sFooterOptionXOffsets).cast());
static sFooterTextOptions: Table<CArray<CArray<crate::global::Link<u8>, 4>, 3>> =
    Table((&raw const crate::data::easy_chat::sFooterTextOptions).cast());
static sMysteryGiftPhrase: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::easy_chat::sMysteryGiftPhrase).cast());
static sPhraseFrameDimensions: Table<CArray<EasyChatPhraseFrameDimensions, 9>> =
    Table((&raw const crate::data::easy_chat::sPhraseFrameDimensions).cast());
static sQuizLadyEasyChatScreens: Table<CArray<sQuizLadyEasyChatScreens_0_t, 4>> =
    Table((&raw const crate::data::easy_chat::sQuizLadyEasyChatScreens).cast());
static sRestrictedWordSpecies: Table<CArray<u16, 1>> =
    Table((&raw const crate::data::easy_chat::sRestrictedWordSpecies).cast());
static sSpritePalettes: Table<CArray<SpritePalette, 5>> =
    Table((&raw const crate::data::easy_chat::sSpritePalettes).cast());
static sSpriteSheets: Table<CArray<SpriteSheet, 4>> =
    Table((&raw const crate::data::easy_chat::sSpriteSheets).cast());
static sSpriteTemplate_ButtonWindow: Table<SpriteTemplate> =
    Table((&raw const crate::data::easy_chat::sSpriteTemplate_ButtonWindow).cast());
static sSpriteTemplate_ModeWindow: Table<SpriteTemplate> =
    Table((&raw const crate::data::easy_chat::sSpriteTemplate_ModeWindow).cast());
static sSpriteTemplate_RectangleCursor: Table<SpriteTemplate> =
    Table((&raw const crate::data::easy_chat::sSpriteTemplate_RectangleCursor).cast());
static sSpriteTemplate_ScrollIndicator: Table<SpriteTemplate> =
    Table((&raw const crate::data::easy_chat::sSpriteTemplate_ScrollIndicator).cast());
static sSpriteTemplate_StartSelectButton: Table<SpriteTemplate> =
    Table((&raw const crate::data::easy_chat::sSpriteTemplate_StartSelectButton).cast());
static sSpriteTemplate_TriangleCursor: Table<SpriteTemplate> =
    Table((&raw const crate::data::easy_chat::sSpriteTemplate_TriangleCursor).cast());
static sTextInputFrameGreen_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::easy_chat::sTextInputFrameGreen_Pal).cast());
static sTextInputFrameOrange_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::easy_chat::sTextInputFrameOrange_Pal).cast());
static sTextInputFrame_Gfx: Table<CArray<u32, 50>> =
    Table((&raw const crate::data::easy_chat::sTextInputFrame_Gfx).cast());
static sText_Clear17: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::easy_chat::sText_Clear17).cast());
static sText_Pal: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::easy_chat::sText_Pal).cast());
static sTitleText_Pal: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::easy_chat::sTitleText_Pal).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sEasyChatScreen: crate::global::Slot<EasyChatScreen> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sScreenControl: crate::global::Slot<EasyChatScreenControl> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sWordData: crate::global::Slot<EasyChatScreenWordData> =
    crate::global::Slot::new();

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Loan<'_, u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}
/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}

pub fn DoEasyChatScreen(
    r#type: u8,
    words: crate::global::Loan<'_, u16>,
    exitCallback: Option<fn()>,
    displayedPersonType: u8,
) {
    ResetTasks();
    let taskId: u8 = CreateTask(Some(Task_InitEasyChatScreen), 0);
    task_set(taskId, tType, r#type as i16);
    task_set(taskId, tPersonType, displayedPersonType as i16);
    SetWordTaskArg(taskId, TASKIDX_WORDS, words.ptr() as usize as u32);
    SetWordTaskArg(taskId, TASKIDX_EXIT_CALLBACK, unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<_, usize>(exitCallback)
    } as u32);
    SetMainCallback2(Some(CB2_EasyChatScreen));
}
pub(crate) fn CB2_EasyChatScreen() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_EasyChatScreen() {
    TransferPlttBuffer();
    LoadOam();
    ProcessSpriteCopyRequests();
}
fn StartEasyChatScreen(taskId: u8, taskFunc: Option<fn(u8)>) {
    task_set_func(taskId, taskFunc);
    task_set(taskId, tState, MAINSTATE_FADE_IN);
}
pub(crate) fn Task_InitEasyChatScreen(taskId: u8) {
    if IsOverworldLinkActive() == 0 {
        while InitEasyChatScreen(taskId) != 0 {}
    } else {
        if InitEasyChatScreen(taskId) == TRUE {
            return;
        }
    }
    StartEasyChatScreen(taskId, Some(Task_EasyChatScreen));
}
pub(crate) fn Task_EasyChatScreen(taskId: u8) {
    let mut funcId: u16 = 0;
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        MAINSTATE_FADE_IN => {
            SetVBlankCallback(Some(VBlankCB_EasyChatScreen));
            BlendPalettes(PALETTES_ALL, 16, 0);
            BeginNormalPaletteFade(PALETTES_ALL, -1, 16, 0, 0);
            *data = MAINSTATE_WAIT_FADE_IN;
        }
        MAINSTATE_HANDLE_INPUT => {
            funcId = HandleEasyChatInput();
            if IsFuncIdForQuizLadyScreen(funcId) != 0 {
                BeginNormalPaletteFade(PALETTES_ALL, -2, 0, 16, 0);
                *data = MAINSTATE_TO_QUIZ_LADY;
                *data.at(6) = funcId as i16;
            } else if funcId == ECFUNC_EXIT {
                BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 0);
                *data = MAINSTATE_EXIT;
            } else if funcId != ECFUNC_NONE {
                PlaySE(SE_SELECT);
                StartEasyChatFunction(funcId);
                *data += 1;
            }
        }
        MAINSTATE_RUN_FUNC => {
            if RunEasyChatFunction() == 0 {
                *data = MAINSTATE_HANDLE_INPUT;
            }
        }
        MAINSTATE_TO_QUIZ_LADY => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                EnterQuizLadyScreen(*data.at(6) as u16);
            }
        }
        MAINSTATE_EXIT => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                ExitEasyChatScreen(unsafe {
                    /* SAFETY: a pointer of the same size, stored as a number. */
                    core::mem::transmute::<usize, Option<fn()>>(GetWordTaskArg(
                        taskId,
                        TASKIDX_EXIT_CALLBACK,
                    ) as usize)
                });
            }
        }
        MAINSTATE_WAIT_FADE_IN if crate::gl!(gPaletteFade.active()) == 0 => {
            *data = MAINSTATE_HANDLE_INPUT;
        }
        _ => {}
    }
}
fn InitEasyChatScreen(taskId: u8) -> u8 {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            SetVBlankCallback(None);
            ResetSpriteData();
            FreeAllSpritePalettes();
            ResetPaletteFade();
        }
        1 => {
            if InitEasyChatScreenWordData() == 0 {
                ExitEasyChatScreen(unsafe {
                    /* SAFETY: a pointer of the same size, stored as a number. */
                    core::mem::transmute::<usize, Option<fn()>>(GetWordTaskArg(
                        taskId,
                        TASKIDX_EXIT_CALLBACK,
                    ) as usize)
                });
            }
        }
        2 => {
            if InitEasyChatScreenStruct(
                *data.at(1) as u8,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        GetWordTaskArg(taskId, TASKIDX_WORDS) as usize as *mut u16
                    )
                },
                *data.at(7) as u8,
            ) == 0
            {
                ExitEasyChatScreen(unsafe {
                    /* SAFETY: a pointer of the same size, stored as a number. */
                    core::mem::transmute::<usize, Option<fn()>>(GetWordTaskArg(
                        taskId,
                        TASKIDX_EXIT_CALLBACK,
                    ) as usize)
                });
            }
        }
        3 => {
            if InitEasyChatScreenControl() == 0 {
                ExitEasyChatScreen(unsafe {
                    /* SAFETY: a pointer of the same size, stored as a number. */
                    core::mem::transmute::<usize, Option<fn()>>(GetWordTaskArg(
                        taskId,
                        TASKIDX_EXIT_CALLBACK,
                    ) as usize)
                });
            }
        }
        4 => {
            if LoadEasyChatScreen() != 0 {
                return TRUE;
            }
        }
        _ => {
            return FALSE;
        }
    }
    *data += 1;
    TRUE
}
fn ExitEasyChatScreen(callback: Option<fn()>) {
    FreeEasyChatScreenControl();
    FreeEasyChatScreenStruct();
    FreeEasyChatScreenWordData();
    FreeAllWindowBuffers();
    SetMainCallback2(callback);
}
#[unsafe(no_mangle)]
pub fn ShowEasyChatScreen() {
    let mut words: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut bard: &crate::global::Global<MauvilleManBard> = crate::global::nothing();
    let mut displayedPersonType: u8 = EASY_CHAT_PERSON_DISPLAY_NONE;
    match crate::ffi::gSpecialVar_0x8004.get() {
        EASY_CHAT_TYPE_PROFILE => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).easyChatProfile[0]
            ));
        }
        EASY_CHAT_TYPE_BATTLE_START => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).easyChatBattleStart[0]
            ));
        }
        EASY_CHAT_TYPE_BATTLE_WON => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).easyChatBattleWon[0]
            ));
        }
        EASY_CHAT_TYPE_BATTLE_LOST => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).easyChatBattleLost[0]
            ));
        }
        4 => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).mail[crate::ffi::gSpecialVar_0x8005.get()].words[0]
            ));
        }
        6 => {
            bard = crate::gl!(&(crate::save_blocks::save1()).oldMan.bard);
            for i in 0..NUM_BARD_SONG_WORDS {
                crate::gl!(bard.newSongLyrics[i] = crate::gl!(bard.songLyrics[i]));
            }
            words = crate::global::Loan::to(crate::gl!(&bard.newSongLyrics[0]));
        }
        EASY_CHAT_TYPE_INTERVIEW => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8005.get()]
                    .bravoTrainer
                    .words[0]
            ));
            displayedPersonType = gSpecialVar_0x8006.get() as u8;
        }
        EASY_CHAT_TYPE_FAN_CLUB => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8005.get()]
                    .fanclubOpinions
                    .words[crate::ffi::gSpecialVar_0x8006.get()]
            ));
            displayedPersonType = EASY_CHAT_PERSON_REPORTER_FEMALE;
        }
        EASY_CHAT_TYPE_DUMMY_SHOW => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8005.get()]
                    .dummy
                    .words[0]
            ));
            displayedPersonType = EASY_CHAT_PERSON_REPORTER_MALE;
        }
        9 => {
            words = crate::global::Loan::to(crate::gl!(&gStringVar3[0])).cast();
            *words = crate::gl!((crate::save_blocks::save1()).dewfordTrends[0].words[0]);
            *words.at(1) = crate::gl!((crate::save_blocks::save1()).dewfordTrends[0].words[1]);
        }
        EASY_CHAT_TYPE_GABBY_AND_TY => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).gabbyAndTyData.quote[0]
            ));
            *words = EC_EMPTY_WORD;
            displayedPersonType = EASY_CHAT_PERSON_REPORTER_FEMALE;
        }
        11 => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8005.get()]
                    .bravoTrainer
                    .words[crate::ffi::gSpecialVar_0x8006.get()]
            ));
            displayedPersonType = EASY_CHAT_PERSON_REPORTER_MALE;
        }
        EASY_CHAT_TYPE_BATTLE_TOWER_INTERVIEW => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8005.get()]
                    .bravoTrainerTower
                    .words[0]
            ));
            displayedPersonType = EASY_CHAT_PERSON_REPORTER_FEMALE;
        }
        13 => {
            words = crate::global::Loan::to(crate::gl!(&gStringVar3[0])).cast();
            InitializeEasyChatWordArray(words, 2);
        }
        EASY_CHAT_TYPE_FAN_QUESTION => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).tvShows[crate::ffi::gSpecialVar_0x8005.get()]
                    .fanClubSpecial
                    .words[0]
            ));
            *words = EC_EMPTY_WORD;
            displayedPersonType = EASY_CHAT_PERSON_BOY;
        }
        15 => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).lilycoveLady.quiz.playerAnswer
            ));
        }
        16 => {
            return;
        }
        17 => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).lilycoveLady.quiz.question[0]
            ));
        }
        18 => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1())
                    .lilycoveLady
                    .quiz
                    .correctAnswer
            ));
        }
        19 => {
            words = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save2()).apprentices[0].speechWon[0]
            ));
        }
        20 => {
            words = GetQuestionnaireWordsPtr();
        }
        _ => {
            return;
        }
    }
    CleanupOverworldWindowsAndTilemaps();
    DoEasyChatScreen(
        gSpecialVar_0x8004.get() as u8,
        words,
        Some(CB2_ReturnToFieldContinueScript),
        displayedPersonType,
    );
}
pub(crate) fn CB2_QuizLadyQuestion() {
    let mut lilycoveLady: crate::global::Loan<'_, LilycoveLady> = crate::global::Link::NULL;
    UpdatePaletteFade();
    match crate::gl!(gMain.state) {
        0 => {
            FadeScreen(FADE_TO_BLACK, 0);
        }
        1 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                lilycoveLady = crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).lilycoveLady
                ));
                (*lilycoveLady).quiz.playerAnswer = EC_EMPTY_WORD;
                CleanupOverworldWindowsAndTilemaps();
                DoQuizQuestionEasyChatScreen();
            }
            return;
        }
        _ => {}
    }
    crate::gl!(gMain.state += 1);
}
#[unsafe(no_mangle)]
pub fn QuizLadyShowQuizQuestion() {
    SetMainCallback2(Some(CB2_QuizLadyQuestion));
}
fn GetQuizLadyScreenByFuncId(funcId: u16) -> i32 {
    for i in 0..4i32 {
        if funcId == sQuizLadyEasyChatScreens[i].funcId {
            return i;
        }
    }
    -1
}
fn IsFuncIdForQuizLadyScreen(funcId: u16) -> u32 {
    (if GetQuizLadyScreenByFuncId(funcId) == -1 {
        FALSE as i32
    } else {
        1
    }) as u32
}
fn EnterQuizLadyScreen(funcId: u16) {
    let i: i32 = GetQuizLadyScreenByFuncId(funcId);
    ResetTasks();
    ExitEasyChatScreen(sQuizLadyEasyChatScreens[i].callback);
}
pub(crate) fn DoQuizAnswerEasyChatScreen() {
    DoEasyChatScreen(
        EASY_CHAT_TYPE_QUIZ_ANSWER,
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).lilycoveLady.quiz.playerAnswer
        )),
        Some(CB2_ReturnToFieldContinueScript),
        EASY_CHAT_PERSON_DISPLAY_NONE,
    );
}
pub(crate) fn DoQuizQuestionEasyChatScreen() {
    DoEasyChatScreen(
        EASY_CHAT_TYPE_QUIZ_QUESTION,
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).lilycoveLady.quiz.question[0]
        )),
        Some(CB2_ReturnToFieldContinueScript),
        EASY_CHAT_PERSON_DISPLAY_NONE,
    );
}
pub(crate) fn DoQuizSetAnswerEasyChatScreen() {
    DoEasyChatScreen(
        EASY_CHAT_TYPE_QUIZ_SET_ANSWER,
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1())
                .lilycoveLady
                .quiz
                .correctAnswer
        )),
        Some(CB2_ReturnToFieldContinueScript),
        EASY_CHAT_PERSON_DISPLAY_NONE,
    );
}
pub(crate) fn DoQuizSetQuestionEasyChatScreen() {
    DoEasyChatScreen(
        EASY_CHAT_TYPE_QUIZ_SET_QUESTION,
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).lilycoveLady.quiz.question[0]
        )),
        Some(CB2_ReturnToFieldContinueScript),
        EASY_CHAT_PERSON_DISPLAY_NONE,
    );
}
fn InitEasyChatScreenStruct(
    r#type: u8,
    words: crate::global::Link<u16>,
    displayedPersonType: u8,
) -> u8 {
    let mut i: i32 = 0;
    sEasyChatScreen.alloc(80);
    if sEasyChatScreen.link().is_null() {
        return FALSE;
    }
    crate::gl!((sEasyChatScreen.r()).r#type = r#type);
    crate::gl!((sEasyChatScreen.r()).savedPhrase = words);
    crate::gl!((sEasyChatScreen.r()).mainCursorColumn = 0);
    crate::gl!((sEasyChatScreen.r()).mainCursorRow = 0);
    crate::gl!((sEasyChatScreen.r()).inAlphabetMode = FALSE);
    crate::gl!((sEasyChatScreen.r()).displayedPersonType = displayedPersonType);
    crate::gl!((sEasyChatScreen.r()).unused = 0);
    let templateId: u8 = GetEachChatScreenTemplateId(r#type);
    if r#type == EASY_CHAT_TYPE_QUIZ_QUESTION {
        GetQuizTitle(crate::global::Loan::to(crate::gl!(
            &(sEasyChatScreen.r()).quizTitle[0]
        )));
        crate::gl!(
            (sEasyChatScreen.r()).titleText =
                crate::global::Loan::to(crate::gl!(&(sEasyChatScreen.r()).quizTitle[0]))
        );
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_QUIZ_QUESTION);
    } else {
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_PHRASE);
        crate::gl!(
            (sEasyChatScreen.r()).titleText = sEasyChatScreenTemplates[templateId].titleText
        );
    }
    crate::gl!((sEasyChatScreen.r()).numColumns = sEasyChatScreenTemplates[templateId].numColumns);
    crate::gl!((sEasyChatScreen.r()).numRows = sEasyChatScreenTemplates[templateId].numRows);
    crate::gl!(
        (sEasyChatScreen.r()).maxWords = crate::gl!((sEasyChatScreen.r()).numColumns)
            * crate::gl!((sEasyChatScreen.r()).numRows)
    );
    crate::gl!((sEasyChatScreen.r()).templateId = templateId);
    if crate::gl!((sEasyChatScreen.r()).maxWords) > 9 {
        crate::gl!((sEasyChatScreen.r()).maxWords = 9);
    }
    if !words.is_null() {
        CpuSet(
            words.cast(),
            crate::global::Loan::to(crate::gl!(&(sEasyChatScreen.r()).currentPhrase[0])).cast(),
            (crate::gl!((sEasyChatScreen.r()).maxWords) as u32 * 2 / 2) & 0x1FFFFF,
        );
    } else {
        i = 0;
        while i < crate::gl!((sEasyChatScreen.r()).maxWords) as i32 {
            crate::gl!((sEasyChatScreen.r()).currentPhrase[i] = EC_EMPTY_WORD);
            i += 1;
        }
        crate::gl!(
            (sEasyChatScreen.r()).savedPhrase =
                crate::global::Loan::to(crate::gl!(&(sEasyChatScreen.r()).currentPhrase[0]))
        );
    }
    crate::gl!(
        (sEasyChatScreen.r()).keyboardLastRow =
            ((GetNumUnlockedEasyChatGroups() as i32 - 1) / 2) as u8 + 1
    );
    TRUE
}
fn FreeEasyChatScreenStruct() {
    if !sEasyChatScreen.link().is_null() {
        Free(sEasyChatScreen.link().cast());
        sEasyChatScreen.clear();
    }
}
fn HandleEasyChatInput() -> u16 {
    match crate::gl!((sEasyChatScreen.r()).inputState) {
        INPUTSTATE_PHRASE => {
            return HandleEasyChatInput_Phrase();
        }
        INPUTSTATE_MAIN_SCREEN_BUTTONS => {
            return HandleEasyChatInput_MainScreenButtons();
        }
        INPUTSTATE_KEYBOARD => {
            return HandleEasyChatInput_Keyboard();
        }
        INPUTSTATE_WORD_SELECT => {
            return HandleEasyChatInput_WordSelect();
        }
        INPUTSTATE_EXIT_PROMPT => {
            return HandleEasyChatInput_ExitPrompt();
        }
        INPUTSTATE_DELETE_ALL_YES_NO => {
            return HandleEasyChatInput_DeleteAllYesNo();
        }
        INPUTSTATE_CONFIRM_WORDS_YES_NO => {
            return HandleEasyChatInput_ConfirmWordsYesNo();
        }
        INPUTSTATE_QUIZ_QUESTION => {
            return HandleEasyChatInput_QuizQuestion();
        }
        INPUTSTATE_WAIT_FOR_MSG => {
            return HandleEasyChatInput_WaitForMsg();
        }
        INPUTSTATE_START_CONFIRM_LYRICS => {
            return HandleEasyChatInput_StartConfirmLyrics();
        }
        INPUTSTATE_CONFIRM_LYRICS_YES_NO => {
            return HandleEasyChatInput_ConfirmLyricsYesNo();
        }
        _ => {}
    }
    ECFUNC_NONE
}
fn IsCurrentFrame2x5() -> u32 {
    match GetEasyChatScreenFrameId() {
        FRAMEID_MAIL | 7 | FRAMEID_QUIZ_SET_QUESTION => {
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn HandleEasyChatInput_Phrase() -> u16 {
    'l2: {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            ClearUnusedField();
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_KEYBOARD);
            crate::gl!((sEasyChatScreen.r()).keyboardColumn = 0);
            crate::gl!((sEasyChatScreen.r()).keyboardRow = 0);
            crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset = 0);
            return ECFUNC_OPEN_KEYBOARD;
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            return StartConfirmExitPrompt();
        } else if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
            return TryConfirmWords();
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorRow -= 1);
            break 'l2;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorColumn -= 1);
            break 'l2;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorRow += 1);
            break 'l2;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorColumn += 1);
            break 'l2;
        }
        return ECFUNC_NONE;
    }
    if crate::gl!((sEasyChatScreen.r()).mainCursorRow) < 0 {
        crate::gl!(
            (sEasyChatScreen.r()).mainCursorRow = sEasyChatScreenTemplates
                [crate::gl!((sEasyChatScreen.r()).templateId)]
            .numRows as i8
        );
    }
    if crate::gl!((sEasyChatScreen.r()).mainCursorRow) as i32
        > sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].numRows as i32
    {
        crate::gl!((sEasyChatScreen.r()).mainCursorRow = 0);
    }
    if crate::gl!((sEasyChatScreen.r()).mainCursorRow) as i32
        == sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].numRows as i32
    {
        if crate::gl!((sEasyChatScreen.r()).mainCursorColumn) > 2 {
            crate::gl!((sEasyChatScreen.r()).mainCursorColumn = 2);
        }
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_MAIN_SCREEN_BUTTONS);
        return ECFUNC_UPDATE_MAIN_CURSOR_ON_BUTTONS;
    }
    if crate::gl!((sEasyChatScreen.r()).mainCursorColumn) < 0 {
        crate::gl!(
            (sEasyChatScreen.r()).mainCursorColumn = sEasyChatScreenTemplates
                [crate::gl!((sEasyChatScreen.r()).templateId)]
            .numColumns as i8
                - 1
        );
    }
    if crate::gl!((sEasyChatScreen.r()).mainCursorColumn) as i32
        >= sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].numColumns as i32
    {
        crate::gl!((sEasyChatScreen.r()).mainCursorColumn = 0);
    }
    if IsCurrentFrame2x5() != 0
        && crate::gl!((sEasyChatScreen.r()).mainCursorColumn) == 1
        && crate::gl!((sEasyChatScreen.r()).mainCursorRow) == 4
    {
        crate::gl!((sEasyChatScreen.r()).mainCursorColumn = 0);
    }
    ECFUNC_UPDATE_MAIN_CURSOR
}
fn HandleEasyChatInput_MainScreenButtons() -> u16 {
    'l2: {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            match crate::gl!((sEasyChatScreen.r()).mainCursorColumn) {
                0 => {
                    return DoDeleteAllButton() as u16;
                }
                1 => {
                    return StartConfirmExitPrompt();
                }
                2 => {
                    return TryConfirmWords();
                }
                3 => {
                    return DoQuizButton() as u16;
                }
                _ => {}
            }
        }
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            return StartConfirmExitPrompt();
        } else if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
            return TryConfirmWords();
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorRow -= 1);
            break 'l2;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorColumn -= 1);
            break 'l2;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorRow = 0);
            break 'l2;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorColumn += 1);
            break 'l2;
        }
        return ECFUNC_NONE;
    }
    if crate::gl!((sEasyChatScreen.r()).mainCursorRow) as i32
        == sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].numRows as i32
    {
        let numFooterColumns: i32 = if FooterHasFourOptions() != 0 { 4 } else { 3 };
        if crate::gl!((sEasyChatScreen.r()).mainCursorColumn) < 0 {
            crate::gl!((sEasyChatScreen.r()).mainCursorColumn = numFooterColumns as i8 - 1);
        }
        if crate::gl!((sEasyChatScreen.r()).mainCursorColumn) as i32 >= numFooterColumns {
            crate::gl!((sEasyChatScreen.r()).mainCursorColumn = 0);
        }
        return ECFUNC_UPDATE_MAIN_CURSOR_ON_BUTTONS;
    }
    if crate::gl!((sEasyChatScreen.r()).mainCursorColumn) as i32
        >= sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].numColumns as i32
    {
        crate::gl!(
            (sEasyChatScreen.r()).mainCursorColumn = sEasyChatScreenTemplates
                [crate::gl!((sEasyChatScreen.r()).templateId)]
            .numColumns as i8
                - 1
        );
    }
    if IsCurrentFrame2x5() != 0
        && crate::gl!((sEasyChatScreen.r()).mainCursorColumn) == 1
        && crate::gl!((sEasyChatScreen.r()).mainCursorRow) == 4
    {
        crate::gl!((sEasyChatScreen.r()).mainCursorColumn = 0);
    }
    crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_PHRASE);
    ECFUNC_UPDATE_MAIN_CURSOR
}
fn HandleEasyChatInput_Keyboard() -> u16 {
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        return ExitKeyboardToMainScreen() as u16;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        if crate::gl!((sEasyChatScreen.r()).keyboardColumn) != -1 {
            return SelectKeyboardGroup() as u16;
        }
        match crate::gl!((sEasyChatScreen.r()).keyboardRow) {
            0 => {
                return StartSwitchKeyboardMode() as u16;
            }
            1 => {
                return DeleteSelectedWord() as u16;
            }
            2 => {
                return ExitKeyboardToMainScreen() as u16;
            }
            _ => {}
        }
    }
    if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
        return StartSwitchKeyboardMode() as u16;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
        return MoveKeyboardCursor(INPUT_UP as i32);
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
        return MoveKeyboardCursor(INPUT_DOWN as i32);
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0 {
        return MoveKeyboardCursor(INPUT_LEFT as i32);
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
        return MoveKeyboardCursor(INPUT_RIGHT as i32);
    }
    ECFUNC_NONE
}
fn HandleEasyChatInput_WordSelect() -> u16 {
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_KEYBOARD);
        return ECFUNC_RETURN_TO_KEYBOARD;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        return SelectNewWord() as u16;
    }
    if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
        return MoveWordSelectCursor(INPUT_START);
    }
    if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
        return MoveWordSelectCursor(INPUT_SELECT);
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
        return MoveWordSelectCursor(INPUT_UP);
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
        return MoveWordSelectCursor(INPUT_DOWN);
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0 {
        return MoveWordSelectCursor(INPUT_LEFT);
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
        return MoveWordSelectCursor(INPUT_RIGHT);
    }
    ECFUNC_NONE
}
fn HandleEasyChatInput_ExitPrompt() -> u16 {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        MENU_B_PRESSED | 1 => {
            crate::gl!((sEasyChatScreen.r()).inputState = GetEasyChatBackupState());
            return ECFUNC_CLOSE_PROMPT;
        }
        0 => {
            gSpecialVar_Result.set(0);
            if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUIZ_SET_QUESTION
                || crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUIZ_SET_ANSWER
            {
                SaveCurrentPhrase();
            }
            return ECFUNC_EXIT;
        }
        _ => {
            return ECFUNC_NONE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn HandleEasyChatInput_ConfirmWordsYesNo() -> u16 {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        MENU_B_PRESSED | 1 => {
            crate::gl!((sEasyChatScreen.r()).inputState = GetEasyChatBackupState());
            return ECFUNC_CLOSE_PROMPT;
        }
        0 => {
            SetSpecialEasyChatResult();
            gSpecialVar_Result.set(GetEasyChatCompleted() as u16);
            SaveCurrentPhrase();
            return ECFUNC_EXIT;
        }
        _ => {
            return ECFUNC_NONE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn HandleEasyChatInput_DeleteAllYesNo() -> u16 {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        MENU_B_PRESSED | 1 => {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_MAIN_SCREEN_BUTTONS);
            return ECFUNC_CLOSE_PROMPT;
        }
        0 => {
            ResetCurrentPhrase();
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_MAIN_SCREEN_BUTTONS);
            return ECFUNC_CLOSE_PROMPT_AFTER_DELETE;
        }
        _ => {
            return ECFUNC_NONE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn HandleEasyChatInput_QuizQuestion() -> u16 {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        return ECFUNC_QUIZ_ANSWER;
    }
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        return StartConfirmExitPrompt();
    }
    ECFUNC_NONE
}
fn HandleEasyChatInput_WaitForMsg() -> u16 {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        crate::gl!((sEasyChatScreen.r()).inputState = GetEasyChatBackupState());
        return ECFUNC_CLOSE_PROMPT;
    }
    ECFUNC_NONE
}
fn HandleEasyChatInput_StartConfirmLyrics() -> u16 {
    crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_CONFIRM_LYRICS_YES_NO);
    ECFUNC_PROMPT_CONFIRM
}
fn HandleEasyChatInput_ConfirmLyricsYesNo() -> u16 {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        MENU_B_PRESSED | 1 => {
            ResetCurrentPhraseToSaved();
            crate::gl!((sEasyChatScreen.r()).inputStateBackup = INPUTSTATE_PHRASE);
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
            return ECFUNC_MSG_SONG_TOO_SHORT;
        }
        0 => {
            gSpecialVar_Result.set(GetEasyChatCompleted() as u16);
            SaveCurrentPhrase();
            return ECFUNC_EXIT;
        }
        _ => {
            return ECFUNC_NONE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn StartConfirmExitPrompt() -> u16 {
    if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_APPRENTICE
        || crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_CONTEST_INTERVIEW
    {
        crate::gl!(
            (sEasyChatScreen.r()).inputStateBackup = crate::gl!((sEasyChatScreen.r()).inputState)
        );
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
        return ECFUNC_MSG_CANT_EXIT;
    } else {
        crate::gl!(
            (sEasyChatScreen.r()).inputStateBackup = crate::gl!((sEasyChatScreen.r()).inputState)
        );
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_EXIT_PROMPT);
        return ECFUNC_PROMPT_EXIT;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DoDeleteAllButton() -> i32 {
    crate::gl!(
        (sEasyChatScreen.r()).inputStateBackup = crate::gl!((sEasyChatScreen.r()).inputState)
    );
    if crate::gl!((sEasyChatScreen.r()).r#type) != EASY_CHAT_TYPE_BARD_SONG {
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_DELETE_ALL_YES_NO);
        return ECFUNC_PROMPT_DELETE_ALL;
    } else {
        crate::gl!(
            (sEasyChatScreen.r()).inputStateBackup = crate::gl!((sEasyChatScreen.r()).inputState)
        );
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
        return ECFUNC_MSG_CANT_DELETE_LYRICS;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn TryConfirmWords() -> u16 {
    crate::gl!(
        (sEasyChatScreen.r()).inputStateBackup = crate::gl!((sEasyChatScreen.r()).inputState)
    );
    if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUIZ_SET_QUESTION {
        if IsQuizQuestionEmpty() != 0 {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
            return ECFUNC_MSG_CREATE_QUIZ;
        }
        if IsQuizAnswerEmpty() != 0 {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
            return ECFUNC_MSG_SELECT_ANSWER;
        }
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_CONFIRM_WORDS_YES_NO);
        return ECFUNC_PROMPT_CONFIRM;
    } else if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUIZ_SET_ANSWER {
        if IsQuizAnswerEmpty() != 0 {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
            return ECFUNC_MSG_SELECT_ANSWER;
        }
        if IsQuizQuestionEmpty() != 0 {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
            return ECFUNC_MSG_CREATE_QUIZ;
        }
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_CONFIRM_WORDS_YES_NO);
        return ECFUNC_PROMPT_CONFIRM;
    } else if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_TRENDY_PHRASE
        || crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_GOOD_SAYING
    {
        if IsCurrentPhraseFull() == 0 {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
            return ECFUNC_MSG_COMBINE_TWO_WORDS;
        }
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_CONFIRM_WORDS_YES_NO);
        return ECFUNC_PROMPT_CONFIRM;
    } else if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_APPRENTICE
        || crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_CONTEST_INTERVIEW
    {
        if IsCurrentPhraseEmpty() != 0 {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WAIT_FOR_MSG);
            return ECFUNC_MSG_CANT_EXIT;
        }
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_CONFIRM_WORDS_YES_NO);
        return ECFUNC_PROMPT_CONFIRM;
    } else if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUESTIONNAIRE {
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_CONFIRM_WORDS_YES_NO);
        return ECFUNC_PROMPT_CONFIRM;
    } else {
        if IsCurrentPhraseEmpty() == TRUE as u32 || GetEasyChatCompleted() == 0 {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_EXIT_PROMPT);
            return ECFUNC_PROMPT_EXIT;
        }
        crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_CONFIRM_WORDS_YES_NO);
        return ECFUNC_PROMPT_CONFIRM;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DoQuizButton() -> i32 {
    crate::gl!(
        (sEasyChatScreen.r()).inputStateBackup = crate::gl!((sEasyChatScreen.r()).inputState)
    );
    match crate::gl!((sEasyChatScreen.r()).r#type) {
        EASY_CHAT_TYPE_QUIZ_ANSWER => {
            return ECFUNC_QUIZ_QUESTION;
        }
        EASY_CHAT_TYPE_QUIZ_SET_QUESTION => {
            SaveCurrentPhrase();
            return ECFUNC_SET_QUIZ_ANSWER;
        }
        EASY_CHAT_TYPE_QUIZ_SET_ANSWER => {
            SaveCurrentPhrase();
            return ECFUNC_SET_QUIZ_QUESTION;
        }
        _ => {
            return ECFUNC_NONE as i32;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetEasyChatBackupState() -> u8 {
    crate::gl!((sEasyChatScreen.r()).inputStateBackup)
}
fn SelectKeyboardGroup() -> i32 {
    if crate::gl!((sEasyChatScreen.r()).inAlphabetMode) == 0 {
        let groupId: u8 = GetUnlockedEasyChatGroupId(GetSelectedGroupIndex() as u8);
        SetSelectedWordGroup(FALSE as u32, groupId as u16);
    } else {
        SetSelectedWordGroup(TRUE as u32, GetSelectedAlphabetGroupId() as u16);
    }
    let numWords: u16 = GetNumWordsInSelectedGroup();
    if numWords == 0 {
        return ECFUNC_NONE as i32;
    }
    crate::gl!((sEasyChatScreen.r()).wordSelectLastRow = ((numWords as i32 - 1) / 2) as u8);
    crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset = 0);
    crate::gl!((sEasyChatScreen.r()).wordSelectColumn = 0);
    crate::gl!((sEasyChatScreen.r()).wordSelectRow = 0);
    crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_WORD_SELECT);
    ECFUNC_OPEN_WORD_SELECT
}
fn ExitKeyboardToMainScreen() -> i32 {
    crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_PHRASE);
    ECFUNC_CLOSE_KEYBOARD
}
fn StartSwitchKeyboardMode() -> i32 {
    crate::gl!((sEasyChatScreen.r()).keyboardColumn = 0);
    crate::gl!((sEasyChatScreen.r()).keyboardRow = 0);
    crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset = 0);
    if crate::gl!((sEasyChatScreen.r()).inAlphabetMode) == 0 {
        crate::gl!((sEasyChatScreen.r()).inAlphabetMode = TRUE);
    } else {
        crate::gl!((sEasyChatScreen.r()).inAlphabetMode = FALSE);
    }
    ECFUNC_SWITCH_KEYBOARD_MODE
}
fn DeleteSelectedWord() -> i32 {
    if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_BARD_SONG {
        PlaySE(SE_FAILURE);
        return ECFUNC_NONE as i32;
    } else {
        SetSelectedWord(EC_EMPTY_WORD);
        return ECFUNC_REPRINT_PHRASE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SelectNewWord() -> i32 {
    let easyChatWord: u16 = GetWordFromSelectedGroup(GetSelectedWordIndex());
    if DummyWordCheck(easyChatWord as i32) != 0 {
        PlaySE(SE_FAILURE);
        return ECFUNC_NONE as i32;
    } else {
        SetSelectedWord(easyChatWord);
        if crate::gl!((sEasyChatScreen.r()).r#type) != EASY_CHAT_TYPE_BARD_SONG {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_PHRASE);
            return ECFUNC_CLOSE_WORD_SELECT;
        } else {
            crate::gl!((sEasyChatScreen.r()).inputState = INPUTSTATE_START_CONFIRM_LYRICS);
            return ECFUNC_PROMPT_CONFIRM_LYRICS;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SaveCurrentPhrase() {
    let mut i: i32 = 0;
    while i < crate::gl!((sEasyChatScreen.r()).maxWords) as i32 {
        *crate::gl!((sEasyChatScreen.r()).savedPhrase).at(i) =
            crate::gl!((sEasyChatScreen.r()).currentPhrase[i]);
        i += 1;
    }
}
fn ResetCurrentPhrase() {
    let mut i: i32 = 0;
    while i < crate::gl!((sEasyChatScreen.r()).maxWords) as i32 {
        crate::gl!((sEasyChatScreen.r()).currentPhrase[i] = EC_EMPTY_WORD);
        i += 1;
    }
}
fn ResetCurrentPhraseToSaved() {
    let mut i: i32 = 0;
    while i < crate::gl!((sEasyChatScreen.r()).maxWords) as i32 {
        crate::gl!(
            (sEasyChatScreen.r()).currentPhrase[i] =
                *crate::gl!((sEasyChatScreen.r()).savedPhrase).at(i)
        );
        i += 1;
    }
}
fn SetSelectedWord(easyChatWord: u16) {
    let index: u16 = GetWordIndexToReplace();
    crate::gl!((sEasyChatScreen.r()).currentPhrase[index] = easyChatWord);
}
fn DidPhraseChange() -> u8 {
    for i in 0..(crate::gl!((sEasyChatScreen.r()).maxWords) as u16) {
        if crate::gl!((sEasyChatScreen.r()).currentPhrase[i])
            != *crate::gl!((sEasyChatScreen.r()).savedPhrase).at(i)
        {
            return TRUE;
        }
    }
    FALSE
}
fn GetEasyChatCompleted() -> u32 {
    if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUIZ_SET_QUESTION
        || crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUIZ_SET_ANSWER
    {
        if IsQuizQuestionEmpty() != 0 {
            return FALSE as u32;
        }
        if IsQuizAnswerEmpty() != 0 {
            return FALSE as u32;
        }
        return TRUE as u32;
    } else {
        return DidPhraseChange() as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn MoveKeyboardCursor(input: i32) -> u16 {
    if crate::gl!((sEasyChatScreen.r()).keyboardColumn) != -1 {
        if crate::gl!((sEasyChatScreen.r()).inAlphabetMode) == 0 {
            return MoveKeyboardCursor_GroupNames(input as u32) as u16;
        } else {
            return MoveKeyboardCursor_Alphabet(input as u32) as u16;
        }
    } else {
        return MoveKeyboardCursor_ButtonWindow(input as u32) as u16;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn MoveKeyboardCursor_GroupNames(input: u32) -> i32 {
    match input {
        INPUT_UP => {
            if crate::gl!((sEasyChatScreen.r()).keyboardRow) as i32
                != -(crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset) as i32)
            {
                if crate::gl!((sEasyChatScreen.r()).keyboardRow) != 0 {
                    crate::gl!((sEasyChatScreen.r()).keyboardRow -= 1);
                    return ECFUNC_UPDATE_KEYBOARD_CURSOR;
                } else {
                    crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset -= 1);
                    return ECFUNC_GROUP_NAMES_SCROLL_UP;
                }
            }
        }
        INPUT_DOWN => {
            if (crate::gl!((sEasyChatScreen.r()).keyboardRow) as i32
                + crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset) as i32)
                < crate::gl!((sEasyChatScreen.r()).keyboardLastRow) as i32 - 1
            {
                let mut funcId: i32 = 0;
                if crate::gl!((sEasyChatScreen.r()).keyboardRow) < 3 {
                    crate::gl!((sEasyChatScreen.r()).keyboardRow += 1);
                    funcId = ECFUNC_UPDATE_KEYBOARD_CURSOR;
                } else {
                    crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset += 1);
                    funcId = ECFUNC_GROUP_NAMES_SCROLL_DOWN;
                }
                ReduceToValidKeyboardColumn();
                return funcId;
            }
        }
        INPUT_LEFT => {
            if crate::gl!((sEasyChatScreen.r()).keyboardColumn) != 0 {
                crate::gl!((sEasyChatScreen.r()).keyboardColumn -= 1);
            } else {
                SetKeyboardCursorInButtonWindow();
            }
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        INPUT_RIGHT => {
            if crate::gl!((sEasyChatScreen.r()).keyboardColumn) < 1 {
                crate::gl!((sEasyChatScreen.r()).keyboardColumn += 1);
                if IsSelectedKeyboardIndexInvalid() != 0 {
                    SetKeyboardCursorInButtonWindow();
                }
            } else {
                SetKeyboardCursorInButtonWindow();
            }
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        _ => {}
    }
    ECFUNC_NONE as i32
}
fn MoveKeyboardCursor_Alphabet(input: u32) -> i32 {
    match input {
        INPUT_UP => {
            if crate::gl!((sEasyChatScreen.r()).keyboardRow) > 0 {
                crate::gl!((sEasyChatScreen.r()).keyboardRow -= 1);
            } else {
                crate::gl!((sEasyChatScreen.r()).keyboardRow = 3);
            }
            ReduceToValidKeyboardColumn();
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        INPUT_DOWN => {
            if crate::gl!((sEasyChatScreen.r()).keyboardRow) < 3 {
                crate::gl!((sEasyChatScreen.r()).keyboardRow += 1);
            } else {
                crate::gl!((sEasyChatScreen.r()).keyboardRow = 0);
            }
            ReduceToValidKeyboardColumn();
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        INPUT_RIGHT => {
            crate::gl!((sEasyChatScreen.r()).keyboardColumn += 1);
            if IsSelectedKeyboardIndexInvalid() != 0 {
                SetKeyboardCursorInButtonWindow();
            }
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        INPUT_LEFT => {
            crate::gl!((sEasyChatScreen.r()).keyboardColumn -= 1);
            if crate::gl!((sEasyChatScreen.r()).keyboardColumn) < 0 {
                SetKeyboardCursorInButtonWindow();
            }
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        _ => {}
    }
    ECFUNC_NONE as i32
}
fn MoveKeyboardCursor_ButtonWindow(input: u32) -> i32 {
    match input {
        INPUT_UP => {
            if crate::gl!((sEasyChatScreen.r()).keyboardRow) != 0 {
                crate::gl!((sEasyChatScreen.r()).keyboardRow -= 1);
            } else {
                crate::gl!((sEasyChatScreen.r()).keyboardRow = 2);
            }
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        INPUT_DOWN => {
            if crate::gl!((sEasyChatScreen.r()).keyboardRow) < 2 {
                crate::gl!((sEasyChatScreen.r()).keyboardRow += 1);
            } else {
                crate::gl!((sEasyChatScreen.r()).keyboardRow = 0);
            }
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        INPUT_LEFT => {
            crate::gl!((sEasyChatScreen.r()).keyboardRow += 1);
            SetKeyboardCursorToLastColumn();
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        INPUT_RIGHT => {
            crate::gl!((sEasyChatScreen.r()).keyboardColumn = 0);
            crate::gl!((sEasyChatScreen.r()).keyboardRow += 1);
            return ECFUNC_UPDATE_KEYBOARD_CURSOR;
        }
        _ => {}
    }
    ECFUNC_NONE as i32
}
fn SetKeyboardCursorInButtonWindow() {
    crate::gl!((sEasyChatScreen.r()).keyboardColumn = -1);
    if crate::gl!((sEasyChatScreen.r()).keyboardRow) != 0 {
        crate::gl!((sEasyChatScreen.r()).keyboardRow -= 1);
    }
}
fn SetKeyboardCursorToLastColumn() {
    if crate::gl!((sEasyChatScreen.r()).inAlphabetMode) == 0 {
        crate::gl!((sEasyChatScreen.r()).keyboardColumn = 1);
        ReduceToValidKeyboardColumn();
    } else {
        crate::gl!(
            (sEasyChatScreen.r()).keyboardColumn =
                GetLastAlphabetColumn(crate::gl!((sEasyChatScreen.r()).keyboardRow) as u8) as i8
        );
    }
}
fn MoveWordSelectCursor(input: u32) -> u16 {
    let mut funcId: u16 = 0;
    match input {
        INPUT_UP => {
            if crate::gl!((sEasyChatScreen.r()).wordSelectRow) as i32
                + crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) as i32
                > 0
            {
                if crate::gl!((sEasyChatScreen.r()).wordSelectRow) > 0 {
                    crate::gl!((sEasyChatScreen.r()).wordSelectRow -= 1);
                    funcId = ECFUNC_UPDATE_WORD_SELECT_CURSOR;
                } else {
                    crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset -= 1);
                    funcId = ECFUNC_WORD_SELECT_SCROLL_UP;
                }
                ReduceToValidWordSelectColumn();
                return funcId;
            }
        }
        INPUT_DOWN => {
            if (crate::gl!((sEasyChatScreen.r()).wordSelectRow) as i32
                + crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) as i32)
                < crate::gl!((sEasyChatScreen.r()).wordSelectLastRow) as i32
            {
                if crate::gl!((sEasyChatScreen.r()).wordSelectRow) < 3 {
                    crate::gl!((sEasyChatScreen.r()).wordSelectRow += 1);
                    funcId = ECFUNC_UPDATE_WORD_SELECT_CURSOR;
                } else {
                    crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset += 1);
                    funcId = ECFUNC_WORD_SELECT_SCROLL_DOWN;
                }
                ReduceToValidWordSelectColumn();
                return funcId;
            }
        }
        INPUT_LEFT => {
            if crate::gl!((sEasyChatScreen.r()).wordSelectColumn) > 0 {
                crate::gl!((sEasyChatScreen.r()).wordSelectColumn -= 1);
            } else {
                crate::gl!((sEasyChatScreen.r()).wordSelectColumn = 1);
            }
            ReduceToValidWordSelectColumn();
            return ECFUNC_UPDATE_WORD_SELECT_CURSOR;
        }
        INPUT_RIGHT => {
            if crate::gl!((sEasyChatScreen.r()).wordSelectColumn) < 1 {
                crate::gl!((sEasyChatScreen.r()).wordSelectColumn += 1);
                if IsSelectedWordIndexInvalid() != 0 {
                    crate::gl!((sEasyChatScreen.r()).wordSelectColumn = 0);
                }
            } else {
                crate::gl!((sEasyChatScreen.r()).wordSelectColumn = 0);
            }
            return ECFUNC_UPDATE_WORD_SELECT_CURSOR;
        }
        INPUT_START => {
            if crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) != 0 {
                if crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) >= NUM_WORD_SELECT_ROWS
                {
                    crate::gl!(
                        (sEasyChatScreen.r()).wordSelectScrollOffset -= NUM_WORD_SELECT_ROWS
                    );
                } else {
                    crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset = 0);
                }
                return ECFUNC_WORD_SELECT_PAGE_UP;
            }
        }
        INPUT_SELECT
            if crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) as i32
                <= crate::gl!((sEasyChatScreen.r()).wordSelectLastRow) as i32
                    - NUM_WORD_SELECT_ROWS as i32 =>
        {
            crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset += NUM_WORD_SELECT_ROWS);
            if crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) as i32
                > crate::gl!((sEasyChatScreen.r()).wordSelectLastRow) as i32
                    - NUM_WORD_SELECT_ROWS as i32
                    + 1
            {
                crate::gl!(
                    (sEasyChatScreen.r()).wordSelectScrollOffset =
                        crate::gl!((sEasyChatScreen.r()).wordSelectLastRow) - NUM_WORD_SELECT_ROWS
                            + 1
                );
            }
            ReduceToValidWordSelectColumn();
            return ECFUNC_WORD_SELECT_PAGE_DOWN;
        }
        _ => {}
    }
    ECFUNC_NONE
}
fn GetWordIndexToReplace() -> u16 {
    crate::gl!((sEasyChatScreen.r()).mainCursorRow) as u16
        * crate::gl!((sEasyChatScreen.r()).numColumns) as u16
        + crate::gl!((sEasyChatScreen.r()).mainCursorColumn) as u16
}
fn GetSelectedGroupIndex() -> u16 {
    NUM_GROUP_NAME_COLUMNS
        * (crate::gl!((sEasyChatScreen.r()).keyboardRow) as u16
            + crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset) as u16)
        + crate::gl!((sEasyChatScreen.r()).keyboardColumn) as u16
}
fn GetSelectedAlphabetGroupId() -> i32 {
    let column: i32 =
        if (crate::gl!((sEasyChatScreen.r()).keyboardColumn) as u8) < NUM_ALPHABET_COLUMNS {
            crate::gl!((sEasyChatScreen.r()).keyboardColumn) as i32
        } else {
            0
        };
    let row: i32 = if (crate::gl!((sEasyChatScreen.r()).keyboardRow) as u8) < NUM_ALPHABET_ROWS {
        crate::gl!((sEasyChatScreen.r()).keyboardRow) as i32
    } else {
        0
    };
    sAlphabetGroupIdMap[row][column] as i32
}
fn GetSelectedWordIndex() -> u16 {
    NUM_WORD_SELECT_COLUMNS
        * (crate::gl!((sEasyChatScreen.r()).wordSelectRow) as u16
            + crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) as u16)
        + crate::gl!((sEasyChatScreen.r()).wordSelectColumn) as u16
}
fn GetLastAlphabetColumn(row: u8) -> u8 {
    match row {
        1 => {
            return 5;
        }
        _ => {
            return 6;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ReduceToValidKeyboardColumn() {
    while IsSelectedKeyboardIndexInvalid() != 0 {
        if crate::gl!((sEasyChatScreen.r()).keyboardColumn) != 0 {
            crate::gl!((sEasyChatScreen.r()).keyboardColumn -= 1);
        } else {
            break;
        }
    }
}
fn ReduceToValidWordSelectColumn() {
    while IsSelectedWordIndexInvalid() != 0 {
        if crate::gl!((sEasyChatScreen.r()).wordSelectColumn) != 0 {
            crate::gl!((sEasyChatScreen.r()).wordSelectColumn -= 1);
        } else {
            break;
        }
    }
}
fn IsSelectedKeyboardIndexInvalid() -> u8 {
    if crate::gl!((sEasyChatScreen.r()).inAlphabetMode) == 0 {
        return (if GetSelectedGroupIndex() >= GetNumUnlockedEasyChatGroups() as u16 {
            TRUE as i32
        } else {
            FALSE as i32
        }) as u8;
    } else {
        return (if crate::gl!((sEasyChatScreen.r()).keyboardColumn) as i32
            > GetLastAlphabetColumn(crate::gl!((sEasyChatScreen.r()).keyboardRow) as u8) as i32
        {
            TRUE as i32
        } else {
            FALSE as i32
        }) as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IsSelectedWordIndexInvalid() -> u8 {
    (if GetSelectedWordIndex() >= GetNumWordsInSelectedGroup() {
        TRUE as i32
    } else {
        FALSE as i32
    }) as u8
}
fn FooterHasFourOptions() -> i32 {
    sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].fourFooterOptions()
        as i32
}
fn GetEasyChatScreenType() -> u8 {
    crate::gl!((sEasyChatScreen.r()).r#type)
}
fn GetEasyChatScreenFrameId() -> u8 {
    sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].frameId()
}
pub fn GetTitleText() -> crate::global::Link<u8> {
    crate::gl!((sEasyChatScreen.r()).titleText)
}
fn GetCurrentPhrase() -> crate::global::Link<u16> {
    crate::global::Loan::to(crate::gl!(&(sEasyChatScreen.r()).currentPhrase[0]))
}
fn GetNumRows() -> u8 {
    crate::gl!((sEasyChatScreen.r()).numRows)
}
fn GetNumColumns() -> u8 {
    crate::gl!((sEasyChatScreen.r()).numColumns)
}
fn GetMainCursorColumn() -> u8 {
    crate::gl!((sEasyChatScreen.r()).mainCursorColumn) as u8
}
fn GetMainCursorRow() -> u8 {
    crate::gl!((sEasyChatScreen.r()).mainCursorRow) as u8
}
fn GetEasyChatInstructionsText(
    mut str1: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut str2: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    *str1 =
        sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].instructionsText1;
    *str2 =
        sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].instructionsText2;
}
fn GetEasyChatConfirmText(
    mut str1: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut str2: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    *str1 = sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].confirmText1;
    *str2 = sEasyChatScreenTemplates[crate::gl!((sEasyChatScreen.r()).templateId)].confirmText2;
}
fn GetEasyChatConfirmExitText(
    mut str1: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut str2: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    match crate::gl!((sEasyChatScreen.r()).r#type) {
        EASY_CHAT_TYPE_MAIL => {
            *str1 = crate::global::Link::table(&crate::data::strings::gText_StopGivingPkmnMail);
            *str2 = crate::global::Link::NULL;
        }
        EASY_CHAT_TYPE_QUIZ_ANSWER | EASY_CHAT_TYPE_QUIZ_QUESTION => {
            *str1 = crate::global::Link::table(&crate::data::strings::gText_LikeToQuitQuiz);
            *str2 = crate::global::Link::table(&crate::data::strings::gText_ChallengeQuestionMark);
        }
        _ => {
            *str1 = crate::global::Link::table(&crate::data::strings::gText_QuitEditing);
            *str2 = crate::global::Link::NULL;
        }
    }
}
fn GetEasyChatConfirmDeletionText(
    mut str1: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut str2: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    *str1 = crate::global::Link::table(&crate::data::strings::gText_AllTextBeingEditedWill);
    *str2 = crate::global::Link::table(&crate::data::strings::gText_BeDeletedThatOkay);
}
fn GetKeyboardCursorColAndRow(
    mut column: crate::global::Loan<'_, i8>,
    mut row: crate::global::Loan<'_, i8>,
) {
    *column = crate::gl!((sEasyChatScreen.r()).keyboardColumn);
    *row = crate::gl!((sEasyChatScreen.r()).keyboardRow);
}
fn GetInAlphabetMode() -> u8 {
    crate::gl!((sEasyChatScreen.r()).inAlphabetMode)
}
fn GetKeyboardScrollOffset() -> u8 {
    crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset)
}
fn GetWordSelectColAndRow(
    mut column: crate::global::Loan<'_, i8>,
    mut row: crate::global::Loan<'_, i8>,
) {
    *column = crate::gl!((sEasyChatScreen.r()).wordSelectColumn);
    *row = crate::gl!((sEasyChatScreen.r()).wordSelectRow);
}
fn GetWordSelectScrollOffset() -> u8 {
    crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset)
}
fn GetWordSelectLastRow() -> u8 {
    crate::gl!((sEasyChatScreen.r()).wordSelectLastRow)
}
fn UnusedDummy() -> u8 {
    FALSE
}
fn CanScrollUp() -> u32 {
    match crate::gl!((sEasyChatScreen.r()).inputState) {
        INPUTSTATE_KEYBOARD => {
            if crate::gl!((sEasyChatScreen.r()).inAlphabetMode) == 0
                && crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset) != 0
            {
                return TRUE as u32;
            }
        }
        INPUTSTATE_WORD_SELECT if crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) != 0 => {
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn CanScrollDown() -> u32 {
    match crate::gl!((sEasyChatScreen.r()).inputState) {
        INPUTSTATE_KEYBOARD => {
            if crate::gl!((sEasyChatScreen.r()).inAlphabetMode) == 0
                && crate::gl!((sEasyChatScreen.r()).keyboardScrollOffset) as i32
                    + NUM_GROUP_NAME_ROWS
                    <= crate::gl!((sEasyChatScreen.r()).keyboardLastRow) as i32 - 1
            {
                return TRUE as u32;
            }
        }
        INPUTSTATE_WORD_SELECT
            if crate::gl!((sEasyChatScreen.r()).wordSelectScrollOffset) as i32
                + NUM_WORD_SELECT_ROWS as i32
                <= crate::gl!((sEasyChatScreen.r()).wordSelectLastRow) as i32 =>
        {
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn FooterHasFourOptions_() -> i32 {
    FooterHasFourOptions()
}
fn IsPhraseDifferentThanPlayerInput(phrase: crate::global::Loan<'_, u16>, phraseLength: u8) -> u8 {
    for i in 0..phraseLength {
        if *phrase.at(i) != crate::gl!((sEasyChatScreen.r()).currentPhrase[i]) {
            return TRUE;
        }
    }
    FALSE
}
fn GetDisplayedPersonType() -> u8 {
    crate::gl!((sEasyChatScreen.r()).displayedPersonType)
}
fn GetEachChatScreenTemplateId(r#type: u8) -> u8 {
    for i in 0..21u32 {
        if sEasyChatScreenTemplates[i].r#type == r#type {
            return i as u8;
        }
    }
    0
}
fn IsCurrentPhraseEmpty() -> u32 {
    for i in 0..(crate::gl!((sEasyChatScreen.r()).maxWords) as i32) {
        if crate::gl!((sEasyChatScreen.r()).currentPhrase[i]) != EC_EMPTY_WORD {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn IsCurrentPhraseFull() -> u32 {
    for i in 0..(crate::gl!((sEasyChatScreen.r()).maxWords) as i32) {
        if crate::gl!((sEasyChatScreen.r()).currentPhrase[i]) == EC_EMPTY_WORD {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn IsQuizQuestionEmpty() -> i32 {
    if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUIZ_SET_QUESTION {
        return IsCurrentPhraseEmpty() as i32;
    }
    let saveBlock1: &crate::global::Global<SaveBlock1> = unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*(crate::load_save::gSaveBlock1Ptr.as_ptr().cast_const())
            .cast::<crate::global::Link<SaveBlock1>>()
            .cast_mut())
        .r()
    };
    for i in 0..(QUIZ_QUESTION_LEN as i32) {
        if crate::gl!(saveBlock1.lilycoveLady.quiz.question[i]) != EC_EMPTY_WORD {
            return FALSE as i32;
        }
    }
    TRUE as i32
}
fn IsQuizAnswerEmpty() -> i32 {
    let mut quiz: &crate::global::Global<LilycoveLadyQuiz> = crate::global::nothing();
    if crate::gl!((sEasyChatScreen.r()).r#type) == EASY_CHAT_TYPE_QUIZ_SET_ANSWER {
        return IsCurrentPhraseEmpty() as i32;
    }
    quiz = crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz);
    if crate::gl!(quiz.correctAnswer) == EC_EMPTY_WORD {
        TRUE as i32
    } else {
        FALSE as i32
    }
}
fn GetQuizTitle(dst: crate::global::Link<u8>) {
    let mut name: CArray<u8, 32> = zeroed();
    let saveBlock1: &crate::global::Global<SaveBlock1> = unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*(crate::load_save::gSaveBlock1Ptr.as_ptr().cast_const())
            .cast::<crate::global::Link<SaveBlock1>>()
            .cast_mut())
        .r()
    };
    DynamicPlaceholderTextUtil_Reset();
    if StringLength(crate::global::Loan::to(crate::gl!(
        &saveBlock1.lilycoveLady.quiz.playerName[0]
    ))) != 0
    {
        TVShowConvertInternationalString(
            crate::global::Loan::items(&mut name),
            crate::global::Loan::to(crate::gl!(&saveBlock1.lilycoveLady.quiz.playerName[0])),
            crate::gl!(saveBlock1.lilycoveLady.quiz.language) as i32,
        );
        DynamicPlaceholderTextUtil_SetPlaceholderPtr(0, unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(name.as_mut_ptr())
        });
    } else {
        DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            0,
            crate::global::Link::table(&crate::data::strings::gText_Lady),
        );
    }
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        dst,
        crate::global::Link::table(&crate::data::strings::gText_F700sQuiz),
    );
}
fn BufferCurrentPhraseToStringVar2() {
    let mut phrase: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(sEasyChatScreen.r()).currentPhrase[0]));
    let mut str: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(&gStringVar2[0]));
    let mut i: i32 = 0;
    while i < crate::gl!((sEasyChatScreen.r()).maxWords) as i32 {
        str = CopyEasyChatWordPadded(str, *phrase, 0);
        *str = 0;
        str = str.at(1);
        phrase = phrase.at(1);
        i += 1;
    }
    str = str.at(-1);
    *str = EOS;
}
fn SetSpecialEasyChatResult() {
    match crate::gl!((sEasyChatScreen.r()).r#type) {
        0 => {
            FlagSet(FLAG_SYS_CHAT_USED);
        }
        EASY_CHAT_TYPE_QUESTIONNAIRE => {
            if DidPlayerInputMysteryGiftPhrase() != 0 {
                gSpecialVar_0x8004.set(2);
            } else {
                gSpecialVar_0x8004.set(0);
            }
        }
        EASY_CHAT_TYPE_TRENDY_PHRASE => {
            BufferCurrentPhraseToStringVar2();
            gSpecialVar_0x8004.set(TrySetTrendyPhrase(crate::global::Loan::to(crate::gl!(
                &(sEasyChatScreen.r()).currentPhrase[0]
            ))) as u16);
        }
        EASY_CHAT_TYPE_GOOD_SAYING => {
            gSpecialVar_0x8004.set(DidPlayerInputABerryMasterWifePhrase());
        }
        _ => {}
    }
}
fn DidPlayerInputMysteryGiftPhrase() -> i32 {
    (IsPhraseDifferentThanPlayerInput(crate::global::Link::first(&sMysteryGiftPhrase), 4) == 0)
        as i32
}
fn DidPlayerInputABerryMasterWifePhrase() -> u16 {
    for i in 0..5i32 {
        if IsPhraseDifferentThanPlayerInput(
            crate::global::Link::first(&sBerryMasterWifePhrases[i]),
            2,
        ) == 0
        {
            return i as u16 + 1;
        }
    }
    0
}
fn ClearUnusedField() {
    crate::gl!((sEasyChatScreen.r()).unused = 0);
}
fn DummyWordCheck(easyChatWord: i32) -> u32 {
    FALSE as u32
}
fn InitEasyChatScreenControl() -> u8 {
    if InitEasyChatScreenControl_() == 0 {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn LoadEasyChatScreen() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sEasyChatBgTemplates), 4);
            SetBgTilemapBuffer(
                3,
                crate::global::Loan::to(crate::gl!(&(sScreenControl.r()).bg3TilemapBuffer[0]))
                    .cast(),
            );
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&(sScreenControl.r()).bg1TilemapBuffer[0]))
                    .cast(),
            );
            InitWindows(crate::global::Rom::of(&sEasyChatWindowTemplates[0]));
            DeactivateAllTextPrinters();
            LoadEasyChatPalettes();
            InitEasyChatBgs();
            {
                let mut tmp: u32 = 0;
                crate::store!(tmp, 0);
                CpuFastSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Link::<u8>::video(OAM as usize).cast(),
                    0x1000100,
                );
            }
        }
        1 => {
            DecompressAndLoadBgGfxUsingHeap(
                3,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gEasyChatWindow_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            CopyToBgTilemapBuffer(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gEasyChatWindow_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            AdjustBgTilemapForFooter();
            BufferFrameTilemap(crate::global::Loan::to(crate::gl!(
                &(sScreenControl.r()).bg1TilemapBuffer[0]
            )));
            AddPhraseWindow();
            AddMainScreenButtonWindow();
            CopyBgTilemapBufferToVram(3);
        }
        2 => {
            DecompressAndLoadBgGfxUsingHeap(
                1,
                crate::global::Rom::of(&*sTextInputFrame_Gfx).link().cast(),
                0,
                0,
                0,
            );
            CopyBgTilemapBufferToVram(1);
        }
        3 => {
            PrintTitle();
            PrintInitialInstructions();
            PrintCurrentPhrase();
            DrawLowerWindow();
        }
        4 => {
            LoadEasyChatGfx();
            if GetEasyChatScreenType() != EASY_CHAT_TYPE_QUIZ_QUESTION {
                CreateMainCursorSprite();
            }
        }
        5 => {
            if IsDma3ManagerBusyWithBgCopy() != 0 {
                return TRUE;
            } else {
                SetWindowDimensions(0, 0, 0, 0);
                SetGpuReg(REG_OFFSET_WININ, 63);
                SetGpuReg(REG_OFFSET_WINOUT, 59);
                ShowBg(3);
                ShowBg(1);
                ShowBg(2);
                ShowBg(0);
                CreateScrollIndicatorSprites();
                CreateStartSelectButtonSprites();
                TryAddInterviewObjectEvents();
            }
        }
        _ => {
            return FALSE;
        }
    }
    crate::gl!((sScreenControl.r()).funcState += 1);
    TRUE
}
fn FreeEasyChatScreenControl() {
    if !sScreenControl.link().is_null() {
        Free(sScreenControl.link().cast());
        sScreenControl.clear();
    }
}
fn StartEasyChatFunction(funcId: u16) {
    crate::gl!((sScreenControl.r()).currentFuncId = funcId);
    crate::gl!((sScreenControl.r()).funcState = 0);
    RunEasyChatFunction();
}
fn RunEasyChatFunction() -> u8 {
    match crate::gl!((sScreenControl.r()).currentFuncId) {
        ECFUNC_NONE => {
            return FALSE;
        }
        1 => {
            return ReprintPhrase();
        }
        ECFUNC_UPDATE_MAIN_CURSOR => {
            return UpdateMainCursor();
        }
        ECFUNC_UPDATE_MAIN_CURSOR_ON_BUTTONS => {
            return UpdateMainCursorOnButtons();
        }
        4 => {
            return ShowConfirmDeleteAllPrompt();
        }
        ECFUNC_PROMPT_EXIT => {
            return ShowConfirmExitPrompt();
        }
        ECFUNC_PROMPT_CONFIRM => {
            return ShowConfirmPrompt();
        }
        ECFUNC_CLOSE_PROMPT => {
            return ClosePrompt();
        }
        ECFUNC_CLOSE_PROMPT_AFTER_DELETE => {
            return ClosePromptAfterDeleteAll();
        }
        ECFUNC_OPEN_KEYBOARD => {
            return OpenKeyboard();
        }
        10 => {
            return CloseKeyboard();
        }
        11 => {
            return OpenWordSelect();
        }
        12 => {
            return CloseWordSelect();
        }
        13 => {
            return ShowConfirmLyricsPrompt();
        }
        ECFUNC_RETURN_TO_KEYBOARD => {
            return ReturnToKeyboard();
        }
        15 => {
            return UpdateKeyboardCursor();
        }
        16 => {
            return GroupNamesScrollDown();
        }
        17 => {
            return GroupNamesScrollUp();
        }
        ECFUNC_UPDATE_WORD_SELECT_CURSOR => {
            return UpdateWordSelectCursor();
        }
        ECFUNC_WORD_SELECT_SCROLL_UP => {
            return WordSelectScrollUp();
        }
        ECFUNC_WORD_SELECT_SCROLL_DOWN => {
            return WordSelectScrollDown();
        }
        ECFUNC_WORD_SELECT_PAGE_UP => {
            return WordSelectPageScrollUp();
        }
        ECFUNC_WORD_SELECT_PAGE_DOWN => {
            return WordSelectPageScrollDown();
        }
        23 => {
            return SwitchKeyboardMode();
        }
        ECFUNC_EXIT => {
            return FALSE;
        }
        25 => {
            return FALSE;
        }
        ECFUNC_QUIZ_ANSWER => {
            return FALSE;
        }
        27 => {
            return FALSE;
        }
        28 => {
            return FALSE;
        }
        ECFUNC_MSG_CREATE_QUIZ => {
            return ShowCreateQuizMsg();
        }
        ECFUNC_MSG_SELECT_ANSWER => {
            return ShowSelectAnswerMsg();
        }
        ECFUNC_MSG_SONG_TOO_SHORT => {
            return ShowSongTooShortMsg();
        }
        32 => {
            return ShowCantDeleteLyricsMsg();
        }
        ECFUNC_MSG_COMBINE_TWO_WORDS => {
            return ShowCombineTwoWordsMsg();
        }
        ECFUNC_MSG_CANT_EXIT => {
            return ShowCantExitMsg();
        }
        _ => {
            return FALSE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ReprintPhrase() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            PrintCurrentPhrase();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn UpdateMainCursor() -> u8 {
    let mut stringWidth: i32 = 0;
    let mut trueStringWidth: i32 = 0;
    let mut str: CArray<u8, 64> = zeroed();
    let currentPhrase: crate::global::Loan<'_, u16> = GetCurrentPhrase();
    let frameId: u8 = GetEasyChatScreenFrameId();
    let cursorColumn: u8 = GetMainCursorColumn();
    let cursorRow: u8 = GetMainCursorRow();
    let numColumns: u8 = GetNumColumns();
    let mut ecWord: crate::global::Loan<'_, u16> =
        currentPhrase.at(cursorRow as i32 * numColumns as i32);
    let mut x: i16 = 8 * sPhraseFrameDimensions[frameId].left() as i16 + 13;
    for i in 0..cursorColumn {
        if *ecWord == EC_EMPTY_WORD {
            stringWidth = 72;
        } else {
            CopyEasyChatWord(crate::global::Loan::items(&mut str), *ecWord);
            stringWidth = GetStringWidth(FONT_NORMAL, crate::global::Loan::items(&mut str), 0);
        }
        trueStringWidth = stringWidth + 17;
        x += trueStringWidth as i16;
        ecWord = ecWord.at(1);
    }
    let y: u8 = 8 * (sPhraseFrameDimensions[frameId].top() + cursorRow * 2);
    SetMainCursorPos(x as u8, y + 8);
    FALSE
}
fn UpdateMainCursorOnButtons() -> u8 {
    let xOffset: u8 = GetFooterOptionXOffset(GetMainCursorColumn() as i32) as u8;
    SetMainCursorPos(xOffset, 96);
    FALSE
}
fn ShowConfirmExitPrompt() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_CONFIRM_EXIT);
            CreateEasyChatYesNoMenu(1);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ShowConfirmPrompt() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_CONFIRM);
            CreateEasyChatYesNoMenu(0);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ShowConfirmDeleteAllPrompt() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_CONFIRM_DELETE);
            CreateEasyChatYesNoMenu(1);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ClosePrompt() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StartMainCursorAnim();
            PrintEasyChatStdMessage(MSG_INSTRUCTIONS);
            PrintCurrentPhrase();
            ShowBg(0);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ClosePromptAfterDeleteAll() -> u8 {
    'l1: {
        let sw1: u16 = crate::gl!((sScreenControl.r()).funcState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            StartMainCursorAnim();
            PrintEasyChatStdMessage(MSG_INSTRUCTIONS);
            PrintCurrentPhrase();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        if fall || sw1 == 1 {
            return IsDma3ManagerBusyWithBgCopy();
        }
    }
    TRUE
}
fn OpenKeyboard() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            HideBg(0);
            SetWindowDimensions(0, 0, 0, 0);
            PrintKeyboardText();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                InitLowerWindowAnim(WINANIM_OPEN_KEYBOARD);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 && UpdateLowerWindowAnim() == 0 {
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        3 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                CreateSideWindowSprites();
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        4 => {
            if ShowSideWindow() == 0 {
                CreateRectangleCursorSprites();
                SetScrollIndicatorXPos(FALSE as u32);
                UpdateScrollIndicatorsVisibility();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        _ => {
            return FALSE;
        }
    }
    TRUE
}
fn CloseKeyboard() -> u8 {
    'l1: {
        let sw1: u16 = crate::gl!((sScreenControl.r()).funcState);
        let mut fall = false;
        if sw1 == 0 {
            DestroyRectangleCursorSprites();
            HideModeWindow();
            HideScrollIndicators();
            crate::gl!((sScreenControl.r()).funcState += 1);
            break 'l1;
        }
        if sw1 == 1 {
            fall = true;
            if DestroySideWindowSprites() == TRUE {
                break 'l1;
            }
            InitLowerWindowAnim(WINANIM_CLOSE_KEYBOARD);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        if fall || sw1 == 2 {
            if UpdateLowerWindowAnim() == 0 {
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                StartMainCursorAnim();
                ShowBg(0);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
            break 'l1;
        }
        if sw1 == 4 {
            return FALSE;
        }
    }
    TRUE
}
fn SwitchKeyboardMode() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            DestroyRectangleCursorSprites();
            HideScrollIndicators();
            SetModeWindowToTransition();
            InitLowerWindowAnim(WINANIM_KEYBOARD_SWITCH_OUT);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            if UpdateLowerWindowAnim() == 0 && IsModeWindowAnimActive() == 0 {
                PrintKeyboardText();
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                InitLowerWindowAnim(WINANIM_KEYBOARD_SWITCH_IN);
                UpdateModeWindowAnim();
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        3 => {
            if UpdateLowerWindowAnim() == 0 && IsModeWindowAnimActive() == 0 {
                UpdateScrollIndicatorsVisibility();
                CreateRectangleCursorSprites();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        4 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn UpdateKeyboardCursor() -> u8 {
    UpdateRectangleCursorPos();
    FALSE
}
fn GroupNamesScrollDown() -> u8 {
    'l1: {
        let sw1: u16 = crate::gl!((sScreenControl.r()).funcState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            InitLowerWindowScroll(1, 4);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        if fall || sw1 == 1 {
            if UpdateLowerWindowScroll() == 0 {
                UpdateRectangleCursorPos();
                UpdateScrollIndicatorsVisibility();
                return FALSE;
            }
            break 'l1;
        }
    }
    TRUE
}
fn GroupNamesScrollUp() -> u8 {
    'l1: {
        let sw1: u16 = crate::gl!((sScreenControl.r()).funcState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            InitLowerWindowScroll(-1, 4);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        if fall || sw1 == 1 {
            if UpdateLowerWindowScroll() == 0 {
                UpdateScrollIndicatorsVisibility();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
            break 'l1;
        }
        if sw1 == 2 {
            return FALSE;
        }
    }
    TRUE
}
fn OpenWordSelect() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            DestroyRectangleCursorSprites();
            HideModeWindow();
            HideScrollIndicators();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            if DestroySideWindowSprites() == 0 {
                ClearWordSelectWindow();
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                InitLowerWindowAnim(WINANIM_OPEN_WORD_SELECT);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        3 => {
            if UpdateLowerWindowAnim() == 0 {
                InitLowerWindowText(TEXT_WORD_SELECT);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        4 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                CreateWordSelectCursorSprite();
                SetScrollIndicatorXPos(TRUE as u32);
                UpdateScrollIndicatorsVisibility();
                UpdateStartSelectButtonsVisibility();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        5 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn CloseWordSelect() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            PrintCurrentPhrase();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            DestroyWordSelectCursorSprite();
            HideScrollIndicators();
            HideStartSelectButtons();
            ClearWordSelectWindow();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                InitLowerWindowAnim(WINANIM_CLOSE_WORD_SELECT);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        3 => {
            if UpdateLowerWindowAnim() == 0 {
                ShowBg(0);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        4 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                StartMainCursorAnim();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        5 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn ShowConfirmLyricsPrompt() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            PrintCurrentPhrase();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            DestroyWordSelectCursorSprite();
            HideScrollIndicators();
            HideStartSelectButtons();
            ClearWordSelectWindow();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                InitLowerWindowAnim(WINANIM_CLOSE_WORD_SELECT);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        3 => {
            if UpdateLowerWindowAnim() == 0 {
                PrintEasyChatStdMessage(MSG_CONFIRM);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        4 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                ShowBg(0);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        5 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                StartMainCursorAnim();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        6 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn ReturnToKeyboard() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            DestroyWordSelectCursorSprite();
            HideScrollIndicators();
            HideStartSelectButtons();
            ClearWordSelectWindow();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                InitLowerWindowAnim(WINANIM_RETURN_TO_KEYBOARD);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        2 => {
            if UpdateLowerWindowAnim() == 0 {
                PrintKeyboardText();
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        3 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                CreateSideWindowSprites();
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        4 if ShowSideWindow() == 0 => {
            CreateRectangleCursorSprites();
            SetScrollIndicatorXPos(FALSE as u32);
            UpdateScrollIndicatorsVisibility();
            crate::gl!((sScreenControl.r()).funcState += 1);
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn UpdateWordSelectCursor() -> u8 {
    UpdateWordSelectCursorPos();
    FALSE
}
fn WordSelectScrollDown() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            PrintWordSelectNextRowDown();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                InitLowerWindowScroll(1, 4);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        2 => {
            if UpdateLowerWindowScroll() == 0 {
                UpdateWordSelectCursorPos();
                UpdateScrollIndicatorsVisibility();
                UpdateStartSelectButtonsVisibility();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        3 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn WordSelectScrollUp() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            PrintWordSelectNextRowUp();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                InitLowerWindowScroll(-1, 4);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        2 => {
            if UpdateLowerWindowScroll() == 0 {
                UpdateScrollIndicatorsVisibility();
                UpdateStartSelectButtonsVisibility();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        3 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn WordSelectPageScrollDown() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            PrintWordSelectRowsPageDown();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                let scrollChange: i16 =
                    GetWordSelectScrollOffset() as i16 - GetLowerWindowScrollOffset() as i16;
                InitLowerWindowScroll(scrollChange, 8);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        2 => {
            if UpdateLowerWindowScroll() == 0 {
                UpdateWordSelectCursorPos();
                UpdateScrollIndicatorsVisibility();
                UpdateStartSelectButtonsVisibility();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        3 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn WordSelectPageScrollUp() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            PrintWordSelectRowsPageUp();
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                let scrollChange: i16 =
                    GetWordSelectScrollOffset() as i16 - GetLowerWindowScrollOffset() as i16;
                InitLowerWindowScroll(scrollChange, 8);
                crate::gl!((sScreenControl.r()).funcState += 1);
            }
        }
        2 => {
            if UpdateLowerWindowScroll() == 0 {
                UpdateScrollIndicatorsVisibility();
                UpdateStartSelectButtonsVisibility();
                crate::gl!((sScreenControl.r()).funcState += 1);
                return FALSE;
            }
        }
        3 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn ShowCreateQuizMsg() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_CREATE_QUIZ);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ShowSelectAnswerMsg() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_SELECT_ANSWER);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ShowSongTooShortMsg() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_SONG_TOO_SHORT);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ShowCantDeleteLyricsMsg() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_CANT_DELETE_LYRICS);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ShowCombineTwoWordsMsg() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_COMBINE_TWO_WORDS);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn ShowCantExitMsg() -> u8 {
    match crate::gl!((sScreenControl.r()).funcState) {
        0 => {
            StopMainCursorAnim();
            PrintEasyChatStdMessage(MSG_CANT_QUIT);
            crate::gl!((sScreenControl.r()).funcState += 1);
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn InitEasyChatScreenControl_() -> u8 {
    sScreenControl.alloc(4864);
    if sScreenControl.link().is_null() {
        return FALSE;
    }
    crate::gl!((sScreenControl.r()).funcState = 0);
    crate::gl!((sScreenControl.r()).mainCursorSprite = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).wordSelectCursorSprite = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).buttonWindowSprite = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).modeWindowSprite = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).scrollIndicatorUpSprite = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).scrollIndicatorDownSprite = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).startButtonSprite = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).selectButtonSprite = crate::global::Link::NULL);
    crate::gl!((sScreenControl.r()).fourFooterOptions = FooterHasFourOptions_() as u8);
    TRUE
}
fn InitEasyChatBgs() {
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    SetGpuReg(0x0, 12352);
}
fn LoadEasyChatPalettes() {
    ResetPaletteFade();
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::graphics::gEasyChatMode_Pal).cast(),
        0,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sTextInputFrameOrange_Pal)
            .link()
            .cast(),
        16,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sTextInputFrameGreen_Pal)
            .link()
            .cast(),
        64,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sTitleText_Pal).link().cast(),
        160,
        8,
    );
    LoadPalette(crate::global::Rom::of(&*sText_Pal).link().cast(), 176, 12);
    LoadPalette(crate::global::Rom::of(&*sText_Pal).link().cast(), 240, 12);
    LoadPalette(crate::global::Rom::of(&*sText_Pal).link().cast(), 48, 12);
}
fn PrintTitle() {
    let titleText: crate::global::Loan<'_, u8> = GetTitleText();
    if titleText.is_null() {
        return;
    }
    let xOffset: i32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, titleText, 144);
    FillWindowPixelBuffer(WIN_TITLE, 0);
    PrintEasyChatTextWithColors(
        WIN_TITLE,
        FONT_NORMAL,
        titleText,
        xOffset as u8,
        1,
        TEXT_SKIP_DRAW,
        TEXT_COLOR_TRANSPARENT,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_LIGHT_GRAY,
    );
    PutWindowTilemap(WIN_TITLE);
    CopyWindowToVram(WIN_TITLE, COPYWIN_FULL);
}
fn PrintEasyChatText(
    windowId: u8,
    fontId: u8,
    str: crate::global::Loan<'_, u8>,
    x: u8,
    y: u8,
    speed: u8,
    callback: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) {
    AddTextPrinterParameterized(windowId, fontId, str, x, y, speed, callback);
}
fn PrintEasyChatTextWithColors(
    windowId: u8,
    fontId: u8,
    str: crate::global::Loan<'_, u8>,
    left: u8,
    top: u8,
    speed: u8,
    bg: u8,
    fg: u8,
    shadow: u8,
) {
    let mut color: CArray<u8, 3> = zeroed();
    color[0] = bg;
    color[1] = fg;
    color[2] = shadow;
    AddTextPrinterParameterized3(
        windowId,
        fontId,
        left,
        top,
        crate::global::Loan::items(&mut color),
        speed as i8,
        str,
    );
}
fn PrintInitialInstructions() {
    FillBgTilemapBufferRect(0, 0, 0, 0, 32, 20, 17);
    LoadUserWindowBorderGfx(WIN_MSG, 1, 224);
    DrawTextBorderOuter(WIN_MSG, 1, 14);
    PrintEasyChatStdMessage(MSG_INSTRUCTIONS);
    PutWindowTilemap(WIN_MSG);
    CopyBgTilemapBufferToVram(0);
}
fn PrintEasyChatStdMessage(msgId: u8) {
    let mut text2: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut text1: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    match msgId {
        MSG_INSTRUCTIONS => {
            GetEasyChatInstructionsText(
                crate::global::Loan::of(&mut text1),
                crate::global::Loan::of(&mut text2),
            );
        }
        MSG_CONFIRM_EXIT => {
            GetEasyChatConfirmExitText(
                crate::global::Loan::of(&mut text1),
                crate::global::Loan::of(&mut text2),
            );
        }
        MSG_CONFIRM => {
            GetEasyChatConfirmText(
                crate::global::Loan::of(&mut text1),
                crate::global::Loan::of(&mut text2),
            );
        }
        MSG_CONFIRM_DELETE => {
            GetEasyChatConfirmDeletionText(
                crate::global::Loan::of(&mut text1),
                crate::global::Loan::of(&mut text2),
            );
        }
        MSG_CREATE_QUIZ => {
            text1 = crate::global::Link::table(&crate::data::strings::gText_CreateAQuiz);
        }
        MSG_SELECT_ANSWER => {
            text1 = crate::global::Link::table(&crate::data::strings::gText_SelectTheAnswer);
        }
        MSG_SONG_TOO_SHORT => {
            text1 = crate::global::Link::table(&crate::data::strings::gText_OnlyOnePhrase);
            text2 = crate::global::Link::table(&crate::data::strings::gText_OriginalSongWillBeUsed);
        }
        MSG_CANT_DELETE_LYRICS => {
            text1 = crate::global::Link::table(&crate::data::strings::gText_LyricsCantBeDeleted);
        }
        MSG_COMBINE_TWO_WORDS => {
            text1 =
                crate::global::Link::table(&crate::data::strings::gText_CombineTwoWordsOrPhrases3);
        }
        MSG_CANT_QUIT => {
            text1 = crate::global::Link::table(&crate::data::strings::gText_YouCannotQuitHere);
            text2 = crate::global::Link::table(&crate::data::strings::gText_SectionMustBeCompleted);
        }
        _ => {}
    }
    FillWindowPixelBuffer(WIN_MSG, 17);
    if !text1.is_null() {
        PrintEasyChatText(WIN_MSG, FONT_NORMAL, text1, 0, 1, TEXT_SKIP_DRAW, None);
    }
    if !text2.is_null() {
        PrintEasyChatText(WIN_MSG, FONT_NORMAL, text2, 0, 17, TEXT_SKIP_DRAW, None);
    }
    CopyWindowToVram(WIN_MSG, COPYWIN_FULL);
}
fn CreateEasyChatYesNoMenu(initialCursorPos: u8) {
    CreateYesNoMenu(
        crate::global::Rom::of(&*sEasyChatYesNoWindowTemplate)
            .link()
            .r(),
        1,
        14,
        initialCursorPos,
    );
}
fn AddPhraseWindow() {
    let mut template: WindowTemplate = zeroed();
    let frameId: u8 = GetEasyChatScreenFrameId();
    template.bg = 3;
    template.tilemapLeft = sPhraseFrameDimensions[frameId].left();
    template.tilemapTop = sPhraseFrameDimensions[frameId].top();
    template.width = sPhraseFrameDimensions[frameId].width;
    template.height = sPhraseFrameDimensions[frameId].height;
    template.paletteNum = 11;
    template.baseBlock = 0x6C;
    crate::gl!((sScreenControl.r()).windowId = AddWindow(&template));
    PutWindowTilemap(crate::gl!((sScreenControl.r()).windowId) as u8);
}
fn PrintCurrentPhrase() {
    let mut strClear: CArray<u8, 4> = zeroed();
    let mut str: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut currentPhrase: crate::global::Loan<'_, u16> = GetCurrentPhrase();
    let numColumns: u8 = GetNumColumns();
    let numRows: u8 = GetNumRows();
    let frameId: i32 = GetEasyChatScreenFrameId() as i32;
    let mut isQuizQuestion: u32 = FALSE as u32;
    if frameId == FRAMEID_QUIZ_QUESTION {
        isQuizQuestion = TRUE as u32;
    }
    FillWindowPixelBuffer(crate::gl!((sScreenControl.r()).windowId) as u8, 17);
    for i in 0..(numRows as i32) {
        crate::c::copy(&mut strClear, &sText_Clear17, 4);
        if isQuizQuestion != 0 {
            strClear[2] = 6;
        }
        str = crate::global::Loan::to(crate::gl!(&(sScreenControl.r()).phrasePrintBuffer[0]));
        crate::gl!((sScreenControl.r()).phrasePrintBuffer[0] = EOS);
        str = StringAppend(str, unsafe {
            /* SAFETY: a local, which `StringAppend` doesn't keep. */
            crate::global::Link::new(strClear.as_mut_ptr())
        });
        for j in 0..(numColumns as i32) {
            if *currentPhrase != EC_EMPTY_WORD {
                str = CopyEasyChatWord(str, *currentPhrase);
                currentPhrase = currentPhrase.at(1);
            } else {
                currentPhrase = currentPhrase.at(1);
                if isQuizQuestion == 0 {
                    str = WriteColorChangeControlCode(str, 0, 4);
                    for k in 0..12i32 {
                        *str = CHAR_HYPHEN;
                        str = str.at(1);
                    }
                    str = WriteColorChangeControlCode(str, 0, 2);
                }
            }
            if isQuizQuestion != 0 {
                strClear[2] = 3;
            }
            str = StringAppend(str, unsafe {
                /* SAFETY: a local, which `StringAppend` doesn't keep. */
                crate::global::Link::new(strClear.as_mut_ptr())
            });
            if (frameId == FRAMEID_MAIL as i32
                || frameId == FRAMEID_QUIZ_QUESTION
                || frameId == FRAMEID_QUIZ_SET_QUESTION as i32)
                && j == 0
                && i == 4
            {
                break;
            }
        }
        *str = EOS;
        PrintEasyChatText(
            crate::gl!((sScreenControl.r()).windowId) as u8,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&(sScreenControl.r()).phrasePrintBuffer[0])),
            0,
            i as u8 * 16 + 1,
            TEXT_SKIP_DRAW,
            None,
        );
    }
    CopyWindowToVram(
        crate::gl!((sScreenControl.r()).windowId) as u8,
        COPYWIN_FULL,
    );
}
fn BufferFrameTilemap(tilemap: crate::global::Loan<'_, u16>) {
    let mut right: i32 = 0;
    let mut bottom: i32 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let frameId: u8 = GetEasyChatScreenFrameId();
    {
        let mut tmp: u32 = 0;
        crate::store!(tmp, 0);
        CpuFastSet(
            crate::global::Loan::of(&mut tmp).cast(),
            tilemap.cast(),
            0x1000200,
        );
    }
    if frameId == FRAMEID_MAIL || frameId == FRAMEID_QUIZ_SET_QUESTION {
        right = sPhraseFrameDimensions[frameId].left() as i32
            + sPhraseFrameDimensions[frameId].width as i32;
        bottom = sPhraseFrameDimensions[frameId].top() as i32
            + sPhraseFrameDimensions[frameId].height as i32;
        for y in (sPhraseFrameDimensions[frameId].top() as i32)..bottom {
            x = sPhraseFrameDimensions[frameId].left() as i32 - 1;
            *tilemap.at(y * 32 + x) = 4101;
            x += 1;
            while x < right {
                *tilemap.at(y * 32 + x) = FRAME_OFFSET_ORANGE;
                x += 1;
            }
            *tilemap.at(y * 32 + x) = 4103;
        }
    } else {
        y = sPhraseFrameDimensions[frameId].top() as i32 - 1;
        x = sPhraseFrameDimensions[frameId].left() as i32 - 1;
        right = sPhraseFrameDimensions[frameId].left() as i32
            + sPhraseFrameDimensions[frameId].width as i32;
        bottom = sPhraseFrameDimensions[frameId].top() as i32
            + sPhraseFrameDimensions[frameId].height as i32;
        *tilemap.at(y * 32 + x) = 4097;
        x += 1;
        while x < right {
            *tilemap.at(y * 32 + x) = 4098;
            x += 1;
        }
        *tilemap.at(y * 32 + x) = 4099;
        y += 1;
        while y < bottom {
            x = sPhraseFrameDimensions[frameId].left() as i32 - 1;
            *tilemap.at(y * 32 + x) = 4101;
            x += 1;
            while x < right {
                *tilemap.at(y * 32 + x) = FRAME_OFFSET_ORANGE;
                x += 1;
            }
            *tilemap.at(y * 32 + x) = 4103;
            y += 1;
        }
        x = sPhraseFrameDimensions[frameId].left() as i32 - 1;
        *tilemap.at(y * 32 + x) = 4105;
        x += 1;
        while x < right {
            *tilemap.at(y * 32 + x) = 4106;
            x += 1;
        }
        *tilemap.at(y * 32 + x) = 4107;
    }
}
fn AdjustBgTilemapForFooter() {
    let mut tilemap: crate::global::Loan<'_, u16> = GetBgTilemapBuffer(3).cast();
    let frameId: u8 = GetEasyChatScreenFrameId();
    match sPhraseFrameDimensions[frameId].footerId {
        FOOTER_ANSWER => {
            tilemap = tilemap.at(672);
            CopyToBgTilemapBufferRect(3, tilemap.cast(), 0, 11, 32, 2);
        }
        FOOTER_QUIZ => {
            tilemap = tilemap.at(768);
            CopyToBgTilemapBufferRect(3, tilemap.cast(), 0, 11, 32, 2);
        }
        3 => {
            CopyToBgTilemapBufferRect(3, tilemap.cast(), 0, 10, 32, 4);
        }
        _ => {}
    }
}
fn DrawLowerWindow() {
    PutWindowTilemap(WIN_INPUT_SELECT);
    CopyBgTilemapBufferToVram(WIN_INPUT_SELECT);
}
fn InitLowerWindowText(whichText: u32) {
    ResetLowerWindowScroll();
    FillWindowPixelBuffer(WIN_INPUT_SELECT, 17);
    match whichText {
        TEXT_GROUPS => {
            PrintKeyboardGroupNames();
        }
        TEXT_ALPHABET => {
            PrintKeyboardAlphabet();
        }
        TEXT_WORD_SELECT => {
            PrintInitialWordSelectText();
        }
        _ => {}
    }
    CopyWindowToVram(WIN_INPUT_SELECT, COPYWIN_GFX);
}
fn PrintKeyboardText() {
    if GetInAlphabetMode() == 0 {
        InitLowerWindowText(TEXT_GROUPS);
    } else {
        InitLowerWindowText(TEXT_ALPHABET);
    }
}
fn PrintKeyboardGroupNames() {
    let mut i: i32 = 0;
    let mut y: i32 = 97;
    loop {
        for x in 0..2i32 {
            let groupId: u8 = GetUnlockedEasyChatGroupId(
                ({
                    let t1 = i;
                    i += 1;
                    t1
                }) as u8,
            );
            if groupId == EC_NUM_GROUPS {
                InitLowerWindowScroll(GetKeyboardScrollOffset() as i16, 0);
                return;
            }
            PrintEasyChatText(
                WIN_INPUT_SELECT,
                FONT_NORMAL,
                GetEasyChatWordGroupName(groupId),
                x as u8 * 84 + 10,
                y as u8,
                TEXT_SKIP_DRAW,
                None,
            );
        }
        y += 16;
    }
}
fn PrintKeyboardAlphabet() {
    for i in 0..4u32 {
        PrintEasyChatText(
            WIN_INPUT_SELECT,
            FONT_NORMAL,
            sEasyChatKeyboardAlphabet[i],
            10,
            97 + i as u8 * 16,
            TEXT_SKIP_DRAW,
            None,
        );
    }
}
fn PrintInitialWordSelectText() {
    PrintWordSelectText(0, NUM_WORD_SELECT_ROWS);
}
fn PrintWordSelectNextRowDown() {
    let wordScroll: u8 = GetWordSelectScrollOffset() + NUM_WORD_SELECT_ROWS - 1;
    EraseWordSelectRows(wordScroll, 1);
    PrintWordSelectText(wordScroll, 1);
}
fn PrintWordSelectNextRowUp() {
    let wordScroll: u8 = GetWordSelectScrollOffset();
    EraseWordSelectRows(wordScroll, 1);
    PrintWordSelectText(wordScroll, 1);
}
fn PrintWordSelectRowsPageDown() {
    let wordScroll: u8 = GetWordSelectScrollOffset();
    let mut maxScroll: u8 = wordScroll + NUM_WORD_SELECT_ROWS;
    let maxRows: u8 = GetWordSelectLastRow() + 1;
    if maxScroll > maxRows {
        maxScroll = maxRows;
    }
    if wordScroll < maxScroll {
        let numRows: u8 = maxScroll - wordScroll;
        EraseWordSelectRows(wordScroll, numRows);
        PrintWordSelectText(wordScroll, numRows);
    }
}
fn PrintWordSelectRowsPageUp() {
    let wordScroll: u8 = GetWordSelectScrollOffset();
    let windowScroll: u8 = GetLowerWindowScrollOffset() as u8;
    if wordScroll < windowScroll {
        let numRows: u8 = windowScroll - wordScroll;
        EraseWordSelectRows(wordScroll, numRows);
        PrintWordSelectText(wordScroll, numRows);
    }
}
fn PrintWordSelectText(scrollOffset: u8, numRows: u8) {
    let mut easyChatWord: u16 = 0;
    let mut wordIndex: i32 = scrollOffset as i32 * NUM_WORD_SELECT_COLUMNS as i32;
    let mut y: i32 = (scrollOffset as i32 * 16 + 96) & 0xFF;
    y += 1;
    for i in 0..(numRows as i32) {
        for j in 0..2i32 {
            easyChatWord = GetWordFromSelectedGroup(
                ({
                    let t1 = wordIndex;
                    wordIndex += 1;
                    t1
                }) as u16,
            );
            if easyChatWord != EC_EMPTY_WORD {
                CopyEasyChatWordPadded(
                    crate::global::Loan::to(crate::gl!(
                        &(sScreenControl.r()).wordSelectPrintBuffer[0]
                    )),
                    easyChatWord,
                    0,
                );
                if DummyWordCheck(easyChatWord as i32) == 0 {
                    PrintEasyChatText(
                        WIN_INPUT_SELECT,
                        FONT_NORMAL,
                        crate::global::Loan::to(crate::gl!(
                            &(sScreenControl.r()).wordSelectPrintBuffer[0]
                        )),
                        (j as u8 * 13 + 3) * 8,
                        y as u8,
                        TEXT_SKIP_DRAW,
                        None,
                    );
                } else {
                    PrintEasyChatTextWithColors(
                        WIN_INPUT_SELECT,
                        FONT_NORMAL,
                        crate::global::Loan::to(crate::gl!(
                            &(sScreenControl.r()).wordSelectPrintBuffer[0]
                        )),
                        (j as u8 * 13 + 3) * 8,
                        y as u8,
                        TEXT_SKIP_DRAW,
                        TEXT_COLOR_WHITE,
                        TEXT_COLOR_LIGHT_RED,
                        0x3,
                    );
                }
            }
        }
        y += 16;
    }
    CopyWindowToVram(WIN_INPUT_SELECT, COPYWIN_GFX);
}
fn EraseWordSelectRows(scrollOffset: u8, numRows: u8) {
    let mut var1: i32 = 0;
    let y: i32 = (scrollOffset as i32 * 16 + 96) & 0xFF;
    let mut var2: i32 = numRows as i32 * 16;
    let var0: i32 = y + var2;
    if var0 > 255 {
        var1 = var0 - 256;
        var2 = 256 - y;
    } else {
        var1 = 0;
    }
    FillWindowPixelRect(WIN_INPUT_SELECT, 17, 0, y as u16, 224, var2 as u16);
    if var1 != 0 {
        FillWindowPixelRect(WIN_INPUT_SELECT, 17, 0, 0, 224, var1 as u16);
    }
}
fn ClearWordSelectWindow() {
    FillWindowPixelBuffer(WIN_INPUT_SELECT, 17);
    CopyWindowToVram(WIN_INPUT_SELECT, COPYWIN_GFX);
}
fn InitLowerWindowAnim(winAnimType: i32) {
    match winAnimType {
        WINANIM_OPEN_KEYBOARD => {
            crate::gl!((sScreenControl.r()).curWindowAnimState = 0);
            crate::gl!((sScreenControl.r()).destWindowAnimState = 10);
        }
        WINANIM_CLOSE_KEYBOARD => {
            crate::gl!((sScreenControl.r()).curWindowAnimState = 9);
            crate::gl!((sScreenControl.r()).destWindowAnimState = 0);
        }
        WINANIM_OPEN_WORD_SELECT => {
            crate::gl!((sScreenControl.r()).curWindowAnimState = 11);
            crate::gl!((sScreenControl.r()).destWindowAnimState = 17);
        }
        WINANIM_CLOSE_WORD_SELECT => {
            crate::gl!((sScreenControl.r()).curWindowAnimState = 17);
            crate::gl!((sScreenControl.r()).destWindowAnimState = 0);
        }
        WINANIM_RETURN_TO_KEYBOARD => {
            crate::gl!((sScreenControl.r()).curWindowAnimState = 17);
            crate::gl!((sScreenControl.r()).destWindowAnimState = 10);
        }
        WINANIM_KEYBOARD_SWITCH_OUT => {
            crate::gl!((sScreenControl.r()).curWindowAnimState = 18);
            crate::gl!((sScreenControl.r()).destWindowAnimState = 22);
        }
        WINANIM_KEYBOARD_SWITCH_IN => {
            crate::gl!((sScreenControl.r()).curWindowAnimState = 22);
            crate::gl!((sScreenControl.r()).destWindowAnimState = 18);
        }
        _ => {}
    }
    crate::gl!(
        (sScreenControl.r()).windowAnimStateDir =
            (if crate::gl!((sScreenControl.r()).curWindowAnimState)
                < crate::gl!((sScreenControl.r()).destWindowAnimState)
            {
                1
            } else {
                -1
            }) as i8
    );
}
fn UpdateLowerWindowAnim() -> u8 {
    if crate::gl!((sScreenControl.r()).curWindowAnimState)
        == crate::gl!((sScreenControl.r()).destWindowAnimState)
    {
        return FALSE;
    }
    crate::gl!(
        (sScreenControl.r()).curWindowAnimState +=
            crate::gl!((sScreenControl.r()).windowAnimStateDir) as u8
    );
    DrawLowerWindowFrame(crate::gl!((sScreenControl.r()).curWindowAnimState));
    let curState: u8 = crate::gl!((sScreenControl.r()).curWindowAnimState);
    let destState: u8 = crate::gl!((sScreenControl.r()).destWindowAnimState);
    (curState as i32 ^ destState as i32 > 0) as u8
}
fn DrawLowerWindowFrame(r#type: u8) {
    FillBgTilemapBufferRect_Palette0(1, 0, 0, 10, 30, 10);
    match r#type {
        0 => {}
        1 => {
            BufferLowerWindowFrame(11, 14, 3, 2);
        }
        2 => {
            BufferLowerWindowFrame(9, 14, 7, 2);
        }
        3 => {
            BufferLowerWindowFrame(7, 14, 11, 2);
        }
        4 => {
            BufferLowerWindowFrame(5, 14, 15, 2);
        }
        5 => {
            BufferLowerWindowFrame(3, 14, 19, 2);
        }
        6 => {
            BufferLowerWindowFrame(1, 14, 23, 2);
        }
        7 => {
            BufferLowerWindowFrame(1, 13, 23, 4);
        }
        8 => {
            BufferLowerWindowFrame(1, 12, 23, 6);
        }
        9 => {
            BufferLowerWindowFrame(1, 11, 23, 8);
        }
        10 => {
            BufferLowerWindowFrame(1, 10, 23, 10);
        }
        11 => {
            BufferLowerWindowFrame(1, 10, 24, 10);
        }
        12 => {
            BufferLowerWindowFrame(1, 10, 25, 10);
        }
        13 => {
            BufferLowerWindowFrame(1, 10, 26, 10);
        }
        14 => {
            BufferLowerWindowFrame(1, 10, 27, 10);
        }
        15 => {
            BufferLowerWindowFrame(1, 10, 28, 10);
        }
        16 => {
            BufferLowerWindowFrame(1, 10, 29, 10);
        }
        17 => {
            BufferLowerWindowFrame(0, 10, 30, 10);
        }
        18 => {
            BufferLowerWindowFrame(1, 10, 23, 10);
        }
        19 => {
            BufferLowerWindowFrame(1, 11, 23, 8);
        }
        20 => {
            BufferLowerWindowFrame(1, 12, 23, 6);
        }
        21 => {
            BufferLowerWindowFrame(1, 13, 23, 4);
        }
        22 => {
            BufferLowerWindowFrame(1, 14, 23, 2);
        }
        _ => {}
    }
    CopyBgTilemapBufferToVram(1);
}
fn BufferLowerWindowFrame(left: i32, top: i32, width: i32, height: i32) {
    let tilemap: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(sScreenControl.r()).bg1TilemapBuffer[0]));
    let right: i32 = left + width - 1;
    let bottom: i32 = top + height - 1;
    let mut x: i32 = left;
    let mut y: i32 = top;
    *tilemap.at(y * 32 + x) = 16385;
    x += 1;
    while x < right {
        *tilemap.at(y * 32 + x) = 16386;
        x += 1;
    }
    *tilemap.at(y * 32 + x) = 16387;
    y += 1;
    while y < bottom {
        *tilemap.at(y * 32 + left) = 16389;
        x = left + 1;
        while x < right {
            *tilemap.at(y * 32 + x) = FRAME_OFFSET_GREEN;
            x += 1;
        }
        *tilemap.at(y * 32 + x) = 16391;
        y += 1;
    }
    *tilemap.at(y * 32 + left) = 16393;
    x = left + 1;
    while x < right {
        *tilemap.at(y * 32 + x) = 16394;
        x += 1;
    }
    *tilemap.at(y * 32 + x) = 16395;
    SetWindowDimensions(
        (left as u8 + 1) * 8,
        (top as u8 + 1) * 8,
        (width as u8 - 2) * 8,
        (height as u8 - 2) * 8,
    );
}
fn ResetLowerWindowScroll() {
    ChangeBgY(2, 0x800, BG_COORD_SET);
    crate::gl!((sScreenControl.r()).scrollOffset = 0);
}
fn InitLowerWindowScroll(scrollChange: i16, speed: u8) {
    let mut bgY: i32 = GetBgY(2);
    crate::gl!((sScreenControl.r()).scrollOffset += scrollChange as u16);
    let yChange: i16 = scrollChange * 16;
    bgY += yChange as i32 * 256;
    if speed != 0 {
        crate::gl!((sScreenControl.r()).scrollDest = bgY);
        crate::gl!((sScreenControl.r()).scrollSpeed = speed as i32 * 256);
        if yChange < 0 {
            crate::gl!(
                (sScreenControl.r()).scrollSpeed = -crate::gl!((sScreenControl.r()).scrollSpeed)
            );
        }
    } else {
        ChangeBgY(2, bgY, BG_COORD_SET);
    }
}
fn UpdateLowerWindowScroll() -> u8 {
    let bgY: i32 = GetBgY(2);
    if bgY == crate::gl!((sScreenControl.r()).scrollDest) {
        return FALSE;
    } else {
        ChangeBgY(
            2,
            crate::gl!((sScreenControl.r()).scrollSpeed),
            BG_COORD_ADD,
        );
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetLowerWindowScrollOffset() -> i32 {
    crate::gl!((sScreenControl.r()).scrollOffset) as i32
}
fn SetWindowDimensions(left: u8, top: u8, width: u8, height: u8) {
    let horizontalDimensions: u16 = ((left as u16) << 8) | (left as u16 + width as u16);
    let verticalDimensions: u16 = ((top as u16) << 8) | (top as u16 + height as u16);
    SetGpuReg(REG_OFFSET_WIN0H, horizontalDimensions);
    SetGpuReg(REG_OFFSET_WIN0V, verticalDimensions);
}
fn LoadEasyChatGfx() {
    LoadSpriteSheets(crate::global::Link::first(&sSpriteSheets));
    LoadSpritePalettes(crate::global::Link::first(&sSpritePalettes));
    for i in 0..4u32 {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sCompressedSpriteSheets[i])
                .link()
                .r(),
        );
    }
}
fn CreateMainCursorSprite() {
    let frameId: u8 = GetEasyChatScreenFrameId();
    let x: i32 = sPhraseFrameDimensions[frameId].left() as i32 * 8 + 13;
    let y: i32 = sPhraseFrameDimensions[frameId].top() as i32 * 8 + 8;
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_TriangleCursor),
        x as i16,
        y as i16,
        2,
    );
    crate::gl!(
        (sScreenControl.r()).mainCursorSprite =
            crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    {
        let gl_i0 = sAnimateCursor;
        crate::gl!(gSprites[spriteId].data[gl_i0] = TRUE as i16)
    };
}
pub(crate) fn SpriteCB_Cursor(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sAnimateCursor]) != 0
        && ({
            crate::gl!(sprite.data[sDelayTimer] += 1);
            crate::gl!(sprite.data[sDelayTimer])
        }) > 2
    {
        crate::gl!(sprite.data[sDelayTimer] = 0);
        if ({
            crate::gl!(sprite.x2 += 1);
            crate::gl!(sprite.x2)
        }) > 0
        {
            crate::gl!(sprite.x2 = -6);
        }
    }
}
fn SetMainCursorPos(x: u8, y: u8) {
    crate::gl!((crate::gl!((sScreenControl.r()).mainCursorSprite).r()).x = x as i16);
    crate::gl!((crate::gl!((sScreenControl.r()).mainCursorSprite).r()).y = y as i16);
    crate::gl!((crate::gl!((sScreenControl.r()).mainCursorSprite).r()).x2 = 0);
    crate::gl!((crate::gl!((sScreenControl.r()).mainCursorSprite).r()).data[sDelayTimer] = 0);
}
fn StopMainCursorAnim() {
    crate::gl!((crate::gl!((sScreenControl.r()).mainCursorSprite).r()).data[sDelayTimer] = 0);
    crate::gl!(
        (crate::gl!((sScreenControl.r()).mainCursorSprite).r()).data[sAnimateCursor] = FALSE as i16
    );
    crate::gl!((crate::gl!((sScreenControl.r()).mainCursorSprite).r()).x2 = 0);
}
fn StartMainCursorAnim() {
    crate::gl!(
        (crate::gl!((sScreenControl.r()).mainCursorSprite).r()).data[sAnimateCursor] = TRUE as i16
    );
}
fn CreateRectangleCursorSprites() {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_RectangleCursor),
        0,
        0,
        3,
    );
    crate::gl!(
        (sScreenControl.r()).rectangleCursorSpriteRight =
            crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).x2 = 32);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_RectangleCursor),
        0,
        0,
        3,
    );
    crate::gl!(
        (sScreenControl.r()).rectangleCursorSpriteLeft =
            crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).x2 = -32);
    crate::gl!(
        (crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).set_hFlip(TRUE as u16)
    );
    UpdateRectangleCursorPos();
}
fn DestroyRectangleCursorSprites() {
    DestroySprite(crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r());
    crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight = crate::global::Link::NULL);
    DestroySprite(crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r());
    crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft = crate::global::Link::NULL);
}
fn UpdateRectangleCursorPos() {
    let mut column: i8 = 0;
    let mut row: i8 = 0;
    if !crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).is_null()
        && !crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).is_null()
    {
        GetKeyboardCursorColAndRow(
            crate::global::Loan::of(&mut column),
            crate::global::Loan::of(&mut row),
        );
        if GetInAlphabetMode() == 0 {
            SetRectangleCursorPos_GroupMode(column, row);
        } else {
            SetRectangleCursorPos_AlphabetMode(column, row);
        }
    }
}
fn SetRectangleCursorPos_GroupMode(column: i8, row: i8) {
    if column != -1 {
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r(),
            RECTCURSOR_ANIM_ON_GROUP,
        );
        crate::gl!(
            (crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).x =
                column as i16 * 84 + 58
        );
        crate::gl!(
            (crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).y =
                row as i16 * 16 + 96
        );
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r(),
            RECTCURSOR_ANIM_ON_GROUP,
        );
        crate::gl!(
            (crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).x =
                column as i16 * 84 + 58
        );
        crate::gl!(
            (crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).y =
                row as i16 * 16 + 96
        );
    } else {
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r(),
            RECTCURSOR_ANIM_ON_BUTTON,
        );
        crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).x = 216);
        crate::gl!(
            (crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).y =
                row as i16 * 16 + 112
        );
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r(),
            RECTCURSOR_ANIM_ON_BUTTON,
        );
        crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).x = 216);
        crate::gl!(
            (crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).y =
                row as i16 * 16 + 112
        );
    }
}
fn SetRectangleCursorPos_AlphabetMode(column: i8, row: i8) {
    let mut anim: i32 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    if column != -1 {
        y = row as i32 * 16 + 96;
        x = 32;
        if column == 6 && row == 0 {
            x = 158;
            anim = RECTCURSOR_ANIM_ON_OTHERS;
        } else {
            x += sAlphabetKeyboardColumnOffsets[if (column as u8) < NUM_ALPHABET_COLUMNS {
                column as i32
            } else {
                0
            }] as i32;
            anim = RECTCURSOR_ANIM_ON_LETTER;
        }
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r(),
            anim as u8,
        );
        crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).x = x as i16);
        crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).y = y as i16);
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r(),
            anim as u8,
        );
        crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).x = x as i16);
        crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).y = y as i16);
    } else {
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r(),
            RECTCURSOR_ANIM_ON_BUTTON,
        );
        crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).x = 216);
        crate::gl!(
            (crate::gl!((sScreenControl.r()).rectangleCursorSpriteRight).r()).y =
                row as i16 * 16 + 112
        );
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r(),
            RECTCURSOR_ANIM_ON_BUTTON,
        );
        crate::gl!((crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).x = 216);
        crate::gl!(
            (crate::gl!((sScreenControl.r()).rectangleCursorSpriteLeft).r()).y =
                row as i16 * 16 + 112
        );
    }
}
fn CreateWordSelectCursorSprite() {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_TriangleCursor),
        0,
        0,
        4,
    );
    crate::gl!(
        (sScreenControl.r()).wordSelectCursorSprite =
            crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    crate::gl!(
        (crate::gl!((sScreenControl.r()).wordSelectCursorSprite).r()).callback =
            Some(SpriteCB_WordSelectCursor)
    );
    crate::gl!(
        (crate::gl!((sScreenControl.r()).wordSelectCursorSprite).r())
            .oam
            .set_priority(2)
    );
    UpdateWordSelectCursorPos();
}
pub(crate) fn SpriteCB_WordSelectCursor(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sDelayTimer] += 1);
        crate::gl!(sprite.data[sDelayTimer])
    }) > 2
    {
        crate::gl!(sprite.data[sDelayTimer] = 0);
        if ({
            crate::gl!(sprite.x2 += 1);
            crate::gl!(sprite.x2)
        }) > 0
        {
            crate::gl!(sprite.x2 = -6);
        }
    }
}
fn UpdateWordSelectCursorPos() {
    let mut column: i8 = 0;
    let mut row: i8 = 0;
    GetWordSelectColAndRow(
        crate::global::Loan::of(&mut column),
        crate::global::Loan::of(&mut row),
    );
    let mut x: i8 = column * 13;
    x = x * 8 + 28;
    let y: i8 = row * 16 + 96;
    SetWordSelectCursorPos(x as u8, y as u8);
}
fn SetWordSelectCursorPos(x: u8, y: u8) {
    if !crate::gl!((sScreenControl.r()).wordSelectCursorSprite).is_null() {
        crate::gl!((crate::gl!((sScreenControl.r()).wordSelectCursorSprite).r()).x = x as i16);
        crate::gl!((crate::gl!((sScreenControl.r()).wordSelectCursorSprite).r()).y = y as i16);
        crate::gl!((crate::gl!((sScreenControl.r()).wordSelectCursorSprite).r()).x2 = 0);
        crate::gl!(
            (crate::gl!((sScreenControl.r()).wordSelectCursorSprite).r()).data[sDelayTimer] = 0
        );
    }
}
fn DestroyWordSelectCursorSprite() {
    if !crate::gl!((sScreenControl.r()).wordSelectCursorSprite).is_null() {
        DestroySprite(crate::gl!((sScreenControl.r()).wordSelectCursorSprite).r());
        crate::gl!((sScreenControl.r()).wordSelectCursorSprite = crate::global::Link::NULL);
    }
}
fn CreateSideWindowSprites() {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ButtonWindow),
        208,
        128,
        6,
    );
    crate::gl!(
        (sScreenControl.r()).buttonWindowSprite =
            crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    crate::gl!((crate::gl!((sScreenControl.r()).buttonWindowSprite).r()).x2 = -64);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ModeWindow),
        208,
        80,
        5,
    );
    crate::gl!(
        (sScreenControl.r()).modeWindowSprite =
            crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    crate::gl!((sScreenControl.r()).modeWindowState = 0);
}
fn ShowSideWindow() -> u8 {
    match crate::gl!((sScreenControl.r()).modeWindowState) {
        0 => {
            crate::gl!((crate::gl!((sScreenControl.r()).buttonWindowSprite).r()).x2 += 8);
            if crate::gl!((crate::gl!((sScreenControl.r()).buttonWindowSprite).r()).x2) >= 0 {
                crate::gl!((crate::gl!((sScreenControl.r()).buttonWindowSprite).r()).x2 = 0);
                if GetInAlphabetMode() == 0 {
                    StartSpriteAnim(
                        crate::gl!((sScreenControl.r()).modeWindowSprite).r(),
                        MODEWINDOW_ANIM_TO_GROUP,
                    );
                } else {
                    StartSpriteAnim(
                        crate::gl!((sScreenControl.r()).modeWindowSprite).r(),
                        MODEWINDOW_ANIM_TO_ALPHABET,
                    );
                }
                crate::gl!((sScreenControl.r()).modeWindowState += 1);
            }
        }
        1 => {
            if crate::gl!((crate::gl!((sScreenControl.r()).modeWindowSprite).r()).animEnded()) != 0
            {
                crate::gl!((sScreenControl.r()).modeWindowState = 2);
                return FALSE;
            }
        }
        _ => {
            return FALSE;
        }
    }
    TRUE
}
fn HideModeWindow() {
    crate::gl!((sScreenControl.r()).modeWindowState = 0);
    StartSpriteAnim(
        crate::gl!((sScreenControl.r()).modeWindowSprite).r(),
        MODEWINDOW_ANIM_TO_HIDDEN,
    );
}
fn DestroySideWindowSprites() -> u8 {
    match crate::gl!((sScreenControl.r()).modeWindowState) {
        0 => {
            if crate::gl!((crate::gl!((sScreenControl.r()).modeWindowSprite).r()).animEnded()) != 0
            {
                crate::gl!((sScreenControl.r()).modeWindowState = 1);
            }
        }
        1 => {
            crate::gl!((crate::gl!((sScreenControl.r()).buttonWindowSprite).r()).x2 -= 8);
            if crate::gl!((crate::gl!((sScreenControl.r()).buttonWindowSprite).r()).x2) <= -64 {
                DestroySprite(crate::gl!((sScreenControl.r()).modeWindowSprite).r());
                DestroySprite(crate::gl!((sScreenControl.r()).buttonWindowSprite).r());
                crate::gl!((sScreenControl.r()).modeWindowSprite = crate::global::Link::NULL);
                crate::gl!((sScreenControl.r()).buttonWindowSprite = crate::global::Link::NULL);
                crate::gl!((sScreenControl.r()).modeWindowState += 1);
                return FALSE;
            }
        }
        _ => {
            return FALSE;
        }
    }
    TRUE
}
fn SetModeWindowToTransition() {
    StartSpriteAnim(
        crate::gl!((sScreenControl.r()).modeWindowSprite).r(),
        MODEWINDOW_ANIM_TRANSITION,
    );
}
fn UpdateModeWindowAnim() {
    if GetInAlphabetMode() == 0 {
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).modeWindowSprite).r(),
            MODEWINDOW_ANIM_TO_GROUP,
        );
    } else {
        StartSpriteAnim(
            crate::gl!((sScreenControl.r()).modeWindowSprite).r(),
            MODEWINDOW_ANIM_TO_ALPHABET,
        );
    }
}
fn IsModeWindowAnimActive() -> u8 {
    (crate::gl!((crate::gl!((sScreenControl.r()).modeWindowSprite).r()).animEnded()) == 0) as u8
}
fn CreateScrollIndicatorSprites() {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ScrollIndicator),
        96,
        80,
        0,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            (sScreenControl.r()).scrollIndicatorUpSprite =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
    }
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ScrollIndicator),
        96,
        156,
        0,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            (sScreenControl.r()).scrollIndicatorDownSprite =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        crate::gl!(
            (crate::gl!((sScreenControl.r()).scrollIndicatorDownSprite).r()).set_vFlip(TRUE as u16)
        );
    }
    HideScrollIndicators();
}
fn UpdateScrollIndicatorsVisibility() {
    crate::gl!(
        (crate::gl!((sScreenControl.r()).scrollIndicatorUpSprite).r())
            .set_invisible((CanScrollUp() == 0) as u16)
    );
    crate::gl!(
        (crate::gl!((sScreenControl.r()).scrollIndicatorDownSprite).r())
            .set_invisible((CanScrollDown() == 0) as u16)
    );
}
fn HideScrollIndicators() {
    crate::gl!(
        (crate::gl!((sScreenControl.r()).scrollIndicatorUpSprite).r()).set_invisible(TRUE as u16)
    );
    crate::gl!(
        (crate::gl!((sScreenControl.r()).scrollIndicatorDownSprite).r()).set_invisible(TRUE as u16)
    );
}
fn SetScrollIndicatorXPos(inWordSelect: u32) {
    if inWordSelect == 0 {
        crate::gl!((crate::gl!((sScreenControl.r()).scrollIndicatorUpSprite).r()).x = 96);
        crate::gl!((crate::gl!((sScreenControl.r()).scrollIndicatorDownSprite).r()).x = 96);
    } else {
        crate::gl!((crate::gl!((sScreenControl.r()).scrollIndicatorUpSprite).r()).x = 120);
        crate::gl!((crate::gl!((sScreenControl.r()).scrollIndicatorDownSprite).r()).x = 120);
    }
}
fn CreateStartSelectButtonSprites() {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_StartSelectButton),
        220,
        84,
        1,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            (sScreenControl.r()).startButtonSprite =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
    }
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_StartSelectButton),
        220,
        156,
        1,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            (sScreenControl.r()).selectButtonSprite =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        StartSpriteAnim(crate::gl!((sScreenControl.r()).selectButtonSprite).r(), 1);
    }
    HideStartSelectButtons();
}
fn UpdateStartSelectButtonsVisibility() {
    crate::gl!(
        (crate::gl!((sScreenControl.r()).startButtonSprite).r())
            .set_invisible((CanScrollUp() == 0) as u16)
    );
    crate::gl!(
        (crate::gl!((sScreenControl.r()).selectButtonSprite).r())
            .set_invisible((CanScrollDown() == 0) as u16)
    );
}
fn HideStartSelectButtons() {
    crate::gl!((crate::gl!((sScreenControl.r()).startButtonSprite).r()).set_invisible(TRUE as u16));
    crate::gl!(
        (crate::gl!((sScreenControl.r()).selectButtonSprite).r()).set_invisible(TRUE as u16)
    );
}
fn TryAddInterviewObjectEvents() {
    let mut graphicsId: i32 = 0;
    match GetDisplayedPersonType() {
        EASY_CHAT_PERSON_REPORTER_MALE => {
            graphicsId = OBJ_EVENT_GFX_REPORTER_M;
        }
        EASY_CHAT_PERSON_REPORTER_FEMALE => {
            graphicsId = OBJ_EVENT_GFX_REPORTER_F;
        }
        EASY_CHAT_PERSON_BOY => {
            graphicsId = OBJ_EVENT_GFX_BOY_1 as i32;
        }
        _ => {
            return;
        }
    }
    if GetEasyChatScreenFrameId() != FRAMEID_INTERVIEW_SHOW_PERSON {
        return;
    }
    let mut spriteId: u8 =
        CreateObjectGraphicsSprite(graphicsId as u16, Some(SpriteCallbackDummy), 76, 40, 0);
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].oam.set_priority(0));
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 2);
    }
    spriteId = CreateObjectGraphicsSprite(
        (if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
            OBJ_EVENT_GFX_RIVAL_BRENDAN_NORMAL as i32
        } else {
            OBJ_EVENT_GFX_RIVAL_MAY_NORMAL as i32
        }) as u16,
        Some(SpriteCallbackDummy),
        52,
        40,
        0,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].oam.set_priority(0));
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 3);
    }
}
pub fn GetFooterIndex() -> i32 {
    let frameId: u8 = GetEasyChatScreenFrameId();
    match sPhraseFrameDimensions[frameId].footerId {
        FOOTER_QUIZ => {
            return FOOTER_QUIZ as i32;
        }
        FOOTER_ANSWER => {
            return FOOTER_ANSWER as i32;
        }
        0 => {
            return FOOTER_NORMAL;
        }
        _ => {
            return NUM_FOOTER_TYPES;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetFooterOptionXOffset(option: i32) -> i32 {
    let footerIndex: i32 = GetFooterIndex();
    if footerIndex < NUM_FOOTER_TYPES {
        return sFooterOptionXOffsets[footerIndex][option] as i32 + 4;
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn AddMainScreenButtonWindow() {
    let mut template: WindowTemplate = zeroed();
    let footerIndex: i32 = GetFooterIndex();
    if footerIndex == NUM_FOOTER_TYPES {
        return;
    }
    template.bg = 3;
    template.tilemapLeft = 1;
    template.tilemapTop = 11;
    template.width = 28;
    template.height = 2;
    template.paletteNum = 11;
    template.baseBlock = 0x34;
    let windowId: u16 = AddWindow(&template);
    FillWindowPixelBuffer(windowId as u8, 17);
    for i in 0..4i32 {
        let str: crate::global::Loan<'_, u8> = sFooterTextOptions[footerIndex][i];
        if !str.is_null() {
            let x: i32 = sFooterOptionXOffsets[footerIndex][i] as i32;
            PrintEasyChatText(windowId as u8, FONT_NORMAL, str, x as u8, 1, 0, None);
        }
    }
    PutWindowTilemap(windowId as u8);
}
fn IsEasyChatGroupUnlocked(groupId: u8) -> u8 {
    match groupId {
        EC_GROUP_TRENDY_SAYING => {
            return FlagGet(FLAG_UNLOCKED_TRENDY_SAYINGS);
        }
        EC_GROUP_EVENTS | EC_GROUP_MOVE_1 | EC_GROUP_MOVE_2 => {
            return FlagGet(FLAG_SYS_GAME_CLEAR);
        }
        EC_GROUP_POKEMON_NATIONAL => {
            return EasyChatIsNationalPokedexEnabled();
        }
        _ => {
            return TRUE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn EasyChat_GetNumWordsInGroup(groupId: u8) -> u16 {
    if groupId == EC_GROUP_POKEMON {
        return GetNationalPokedexCount(FLAG_GET_SEEN);
    }
    if IsEasyChatGroupUnlocked(groupId) != 0 {
        return gEasyChatGroups[groupId].numEnabledWords;
    }
    0
}
fn IsEasyChatWordInvalid(easyChatWord: u16) -> u8 {
    let mut numWords: u16 = 0;
    let mut list: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    if easyChatWord == EC_EMPTY_WORD {
        return FALSE;
    }
    let groupId: u8 = (easyChatWord >> 9) as u8;
    let index: u32 = easyChatWord as u32 & 511;
    if groupId >= EC_NUM_GROUPS {
        return TRUE;
    }
    numWords = gEasyChatGroups[groupId].numWords;
    match groupId {
        EC_GROUP_POKEMON | EC_GROUP_POKEMON_NATIONAL | EC_GROUP_MOVE_1 | EC_GROUP_MOVE_2 => {
            list = {
                /* SAFETY: the game is the only user, as in C. */
                gEasyChatGroups[groupId].wordData.valueList()
            };
            for i in 0..numWords {
                if index == *list.at(i) as u32 {
                    return FALSE;
                }
            }
            return TRUE;
        }
        _ => {}
    }
    if index >= numWords as u32 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn IsBardWordInvalid(easyChatWord: u16) -> u8 {
    let mut numWordsInGroup: i32 = 0;
    let groupId: u8 = (easyChatWord >> 9) as u8;
    let index: u32 = easyChatWord as u32 & 511;
    if groupId >= EC_NUM_GROUPS {
        return TRUE;
    }
    match groupId {
        EC_GROUP_POKEMON | EC_GROUP_POKEMON_NATIONAL => {
            numWordsInGroup =
                (*crate::c::view::<u16, _>(&crate::data::bard_music::gNumBardWords_Species)) as i32;
        }
        EC_GROUP_MOVE_1 | EC_GROUP_MOVE_2 => {
            numWordsInGroup =
                (*crate::c::view::<u16, _>(&crate::data::bard_music::gNumBardWords_Moves)) as i32;
        }
        _ => {
            numWordsInGroup = gEasyChatGroups[groupId].numWords as i32;
        }
    }
    if numWordsInGroup as u32 <= index {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetEasyChatWord(groupId: u8, index: u16) -> crate::global::Link<u8> {
    match groupId {
        EC_GROUP_POKEMON | EC_GROUP_POKEMON_NATIONAL => {
            return crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[index],
            );
        }
        EC_GROUP_MOVE_1 | EC_GROUP_MOVE_2 => {
            return crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[index],
            );
        }
        _ => {
            return crate::gl!((gEasyChatGroups[groupId].wordData.words.at(index).r()).text);
        }
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub fn CopyEasyChatWord<'a>(
    mut dest: crate::global::Loan<'a, u8>,
    easyChatWord: u16,
) -> crate::global::Loan<'a, u8> {
    let mut resultStr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if IsEasyChatWordInvalid(easyChatWord) != 0 {
        resultStr = StringCopy(
            dest,
            crate::global::Link::table(&crate::data::strings::gText_ThreeQuestionMarks),
        );
    } else if easyChatWord != EC_EMPTY_WORD {
        let index: u16 = easyChatWord & 511;
        let groupId: u8 = (easyChatWord >> 9) as u8;
        resultStr = StringCopy(dest, GetEasyChatWord(groupId, index));
    } else {
        *dest = EOS;
        resultStr = dest;
    }
    resultStr
}
#[unsafe(no_mangle)]
pub fn ConvertEasyChatWordsToString<'a>(
    mut dest: crate::global::Loan<'a, u8>,
    mut src: crate::global::Loan<'a, u16>,
    columns: u16,
    rows: u16,
) -> crate::global::Loan<'a, u8> {
    let numColumns: u16 = columns - 1;
    for i in 0..rows {
        for j in 0..numColumns {
            dest = CopyEasyChatWord(dest, *src);
            if *src != EC_EMPTY_WORD {
                *dest = CHAR_SPACE;
                dest = dest.at(1);
            }
            src = src.at(1);
        }
        dest = CopyEasyChatWord(
            dest,
            *({
                let t2 = src;
                src = src.at(1);
                t2
            }),
        );
        *dest = CHAR_NEWLINE;
        dest = dest.at(1);
    }
    dest = dest.at(-1);
    *dest = EOS;
    dest
}
fn UnusedConvertEasyChatWordsToString<'a>(
    mut dest: crate::global::Link<u8>,
    mut src: crate::global::Loan<'a, u16>,
    mut columns: u16,
    rows: u16,
) -> crate::global::Loan<'a, u8> {
    let mut notEmpty: i32 = 0;
    let numColumns: u16 = columns;
    let mut lineNumber: i32 = 0;
    columns -= 1;
    for i in 0..rows {
        'l1: {
            let str: crate::global::Loan<'_, u16> = src;
            notEmpty = FALSE as i32;
            for j in 0..numColumns {
                if *str.at(j) != EC_EMPTY_WORD {
                    notEmpty = TRUE as i32;
                }
            }
            if notEmpty == 0 {
                src = src.at(numColumns);
                break 'l1;
            }
            for k in 0..columns {
                dest = CopyEasyChatWord(dest, *src);
                if *src != EC_EMPTY_WORD {
                    *dest = CHAR_SPACE;
                    dest = dest.at(1);
                }
                src = src.at(1);
            }
            dest = CopyEasyChatWord(
                dest,
                *({
                    let t2 = src;
                    src = src.at(1);
                    t2
                }),
            );
            if lineNumber == 0 {
                *dest = CHAR_NEWLINE;
            } else {
                *dest = CHAR_PROMPT_SCROLL;
            }
            dest = dest.at(1);
            lineNumber += 1;
        }
    }
    dest = dest.at(-1);
    *dest = EOS;
    dest
}
fn GetEasyChatWordStringLength(easyChatWord: u16) -> u16 {
    if easyChatWord == EC_EMPTY_WORD {
        return 0;
    }
    if IsEasyChatWordInvalid(easyChatWord) != 0 {
        return StringLength(crate::global::Link::table(
            &crate::data::strings::gText_ThreeQuestionMarks,
        ));
    } else {
        let index: u16 = easyChatWord & 511;
        let groupId: u8 = (easyChatWord >> 9) as u8;
        return StringLength(GetEasyChatWord(groupId, index));
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CanPhraseFitInXRowsYCols(
    mut easyChatWords: crate::global::Loan<'_, u16>,
    numRows: u8,
    numColumns: u8,
    maxLength: u16,
) -> u8 {
    for i in 0..numColumns {
        let mut totalLength: u16 = numRows as u16 - 1;
        for j in 0..numRows {
            totalLength += GetEasyChatWordStringLength(
                *({
                    let t2 = easyChatWords;
                    easyChatWords = easyChatWords.at(1);
                    t2
                }),
            );
        }
        if totalLength > maxLength {
            return TRUE;
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn GetRandomEasyChatWordFromGroup(groupId: u16) -> u16 {
    let mut index: u16 = rem_i32(Random() as i32, gEasyChatGroups[groupId].numWords as i32) as u16;
    if groupId == EC_GROUP_POKEMON as u16
        || groupId == EC_GROUP_POKEMON_NATIONAL as u16
        || groupId == EC_GROUP_MOVE_1 as u16
        || groupId == EC_GROUP_MOVE_2 as u16
    {
        index = {
            /* SAFETY: the game is the only user, as in C. */
            *gEasyChatGroups[groupId].wordData.valueList().at(index)
        };
    }
    (groupId & 127) << 9 | index & 511
}
pub fn GetRandomEasyChatWordFromUnlockedGroup(groupId: u16) -> u16 {
    if IsEasyChatGroupUnlocked(groupId as u8) == 0 {
        return EC_EMPTY_WORD;
    }
    if groupId == EC_GROUP_POKEMON as u16 {
        return GetRandomUnlockedEasyChatPokemon();
    }
    GetRandomEasyChatWordFromGroup(groupId)
}
#[unsafe(no_mangle)]
pub fn ShowEasyChatProfile() {
    let mut easyChatWords: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut columns: i32 = 0;
    let mut rows: i32 = 0;
    match crate::ffi::gSpecialVar_0x8004.get() {
        0 => {
            easyChatWords = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).easyChatProfile[0]
            ));
            columns = 2;
            rows = 2;
        }
        1 => {
            easyChatWords = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).easyChatBattleStart[0]
            ));
            if CanPhraseFitInXRowsYCols(
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).easyChatBattleStart[0]
                )),
                3,
                2,
                18,
            ) != 0
            {
                columns = 2;
                rows = 3;
            } else {
                columns = 3;
                rows = 2;
            }
        }
        2 => {
            easyChatWords = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).easyChatBattleWon[0]
            ));
            columns = 3;
            rows = 2;
        }
        3 => {
            easyChatWords = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).easyChatBattleLost[0]
            ));
            columns = 3;
            rows = 2;
        }
        _ => {
            return;
        }
    }
    ConvertEasyChatWordsToString(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        easyChatWords,
        columns as u16,
        rows as u16,
    );
    ShowFieldAutoScrollMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
}
#[unsafe(no_mangle)]
pub fn BufferDeepLinkPhrase() {
    let groupId: i32 = if Random() as i32 & 1 != 0 {
        EC_GROUP_HOBBIES
    } else {
        EC_GROUP_LIFESTYLE
    };
    let easyChatWord: u16 = GetRandomEasyChatWordFromUnlockedGroup(groupId as u16);
    CopyEasyChatWord(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        easyChatWord,
    );
}
fn IsTrendySayingUnlocked(wordIndex: u8) -> u8 {
    let byteOffset: i32 = wordIndex as i32 / 8;
    let shift: i32 = wordIndex as i32 % 8;
    shr_i32(
        crate::gl!((crate::save_blocks::save1()).unlockedTrendySayings[byteOffset]) as i32,
        shift as u32,
    ) as u8
        & 1
}
#[unsafe(no_mangle)]
pub fn UnlockTrendySaying(wordIndex: u8) {
    if wordIndex < NUM_TRENDY_SAYINGS {
        let byteOffset: i32 = wordIndex as i32 / 8;
        let shift: i32 = wordIndex as i32 % 8;
        crate::gl!(
            (crate::save_blocks::save1()).unlockedTrendySayings[byteOffset] |=
                shl_i32(1, shift as u32) as u8
        );
    }
}
fn GetNumTrendySayingsUnlocked() -> u8 {
    let mut numUnlocked: u8 = 0;
    for i in 0..NUM_TRENDY_SAYINGS {
        if IsTrendySayingUnlocked(i) != 0 {
            numUnlocked += 1;
        }
    }
    numUnlocked
}
pub fn UnlockRandomTrendySaying() -> u16 {
    let numUnlocked: u8 = GetNumTrendySayingsUnlocked();
    if numUnlocked == NUM_TRENDY_SAYINGS {
        return EC_EMPTY_WORD;
    }
    let mut numToSkip: u16 = rem_i32(
        Random() as i32,
        NUM_TRENDY_SAYINGS as i32 - numUnlocked as i32,
    ) as u16;
    for i in 0..(NUM_TRENDY_SAYINGS as u16) {
        if IsTrendySayingUnlocked(i as u8) == 0 {
            if numToSkip != 0 {
                numToSkip -= 1;
            } else {
                UnlockTrendySaying(i as u8);
                return 10240 | i & 511;
            }
        }
    }
    EC_EMPTY_WORD
}
fn GetRandomUnlockedTrendySaying() -> u16 {
    let mut n: u16 = GetNumTrendySayingsUnlocked() as u16;
    if n == 0 {
        return EC_EMPTY_WORD;
    }
    n = rem_i32(Random() as i32, n as i32) as u16;
    for i in 0..(NUM_TRENDY_SAYINGS as u16) {
        if IsTrendySayingUnlocked(i as u8) != 0 {
            if n != 0 {
                n -= 1;
            } else {
                return 10240 | i & 511;
            }
        }
    }
    EC_EMPTY_WORD
}
fn EasyChatIsNationalPokedexEnabled() -> u8 {
    IsNationalPokedexEnabled() as u8
}
fn GetRandomUnlockedEasyChatPokemon() -> u16 {
    let mut numWords: u16 = 0;
    let mut index: u16 = EasyChat_GetNumWordsInGroup(EC_GROUP_POKEMON);
    if index == 0 {
        return EC_EMPTY_WORD;
    }
    index = rem_i32(Random() as i32, index as i32) as u16;
    let mut species: crate::global::Loan<'_, u16> = {
        /* SAFETY: the game is the only user, as in C. */
        gEasyChatGroups[0].wordData.valueList()
    };
    numWords = gEasyChatGroups[0].numWords;
    for i in 0..numWords {
        let dexNum: u16 = SpeciesToNationalPokedexNum(*species);
        if GetSetPokedexFlag(dexNum, FLAG_GET_SEEN) != 0 {
            if index != 0 {
                index -= 1;
            } else {
                return EC_GROUP_POKEMON as u16 | *species & 511;
            }
        }
        species = species.at(1);
    }
    EC_EMPTY_WORD
}
#[unsafe(no_mangle)]
pub fn InitEasyChatPhrases() {
    for i in 0..4u16 {
        crate::gl!((crate::save_blocks::save1()).easyChatProfile[i] = sDefaultProfileWords[i]);
    }
    let mut i: u16 = 0;
    while i < EASY_CHAT_BATTLE_WORDS_COUNT as u16 {
        crate::gl!(
            (crate::save_blocks::save1()).easyChatBattleStart[i] = sDefaultBattleStartWords[i]
        );
        i += 1;
    }
    for i in 0..(EASY_CHAT_BATTLE_WORDS_COUNT as u16) {
        crate::gl!((crate::save_blocks::save1()).easyChatBattleWon[i] = sDefaultBattleWonWords[i]);
    }
    for i in 0..(EASY_CHAT_BATTLE_WORDS_COUNT as u16) {
        crate::gl!(
            (crate::save_blocks::save1()).easyChatBattleLost[i] = sDefaultBattleLostWords[i]
        );
    }
    for i in 0..(MAIL_COUNT as u16) {
        for j in 0..MAIL_WORDS_COUNT {
            crate::gl!((crate::save_blocks::save1()).mail[i].words[j] = EC_EMPTY_WORD);
        }
    }
    for i in 0..5u16 {
        crate::gl!((crate::save_blocks::save1()).unlockedTrendySayings[i] = 0);
    }
}
fn InitEasyChatScreenWordData() -> u8 {
    sWordData.alloc(15268);
    if sWordData.link().is_null() {
        return FALSE;
    }
    SetUnlockedEasyChatGroups();
    SetUnlockedWordsByAlphabet();
    TRUE
}
fn FreeEasyChatScreenWordData() {
    if !sWordData.link().is_null() {
        Free(sWordData.link().cast());
        sWordData.clear();
    }
}
fn SetUnlockedEasyChatGroups() {
    crate::gl!((sWordData.r()).numUnlockedGroups = 0);
    if GetNationalPokedexCount(FLAG_GET_SEEN) != 0 {
        crate::gl!(
            (sWordData.r()).unlockedGroupIds[{
                let t1 = crate::gl!((sWordData.r()).numUnlockedGroups);
                crate::gl!((sWordData.r()).numUnlockedGroups += 1);
                t1
            }] = EC_GROUP_POKEMON as u16
        );
    }
    let mut i: i32 = EC_GROUP_TRAINER;
    while i <= EC_GROUP_ADJECTIVES {
        crate::gl!(
            (sWordData.r()).unlockedGroupIds[{
                let t2 = crate::gl!((sWordData.r()).numUnlockedGroups);
                crate::gl!((sWordData.r()).numUnlockedGroups += 1);
                t2
            }] = i as u16
        );
        i += 1;
    }
    if FlagGet(FLAG_SYS_GAME_CLEAR) != 0 {
        crate::gl!(
            (sWordData.r()).unlockedGroupIds[{
                let t3 = crate::gl!((sWordData.r()).numUnlockedGroups);
                crate::gl!((sWordData.r()).numUnlockedGroups += 1);
                t3
            }] = EC_GROUP_EVENTS as u16
        );
        crate::gl!(
            (sWordData.r()).unlockedGroupIds[{
                let t4 = crate::gl!((sWordData.r()).numUnlockedGroups);
                crate::gl!((sWordData.r()).numUnlockedGroups += 1);
                t4
            }] = EC_GROUP_MOVE_1 as u16
        );
        crate::gl!(
            (sWordData.r()).unlockedGroupIds[{
                let t5 = crate::gl!((sWordData.r()).numUnlockedGroups);
                crate::gl!((sWordData.r()).numUnlockedGroups += 1);
                t5
            }] = EC_GROUP_MOVE_2 as u16
        );
    }
    if FlagGet(FLAG_UNLOCKED_TRENDY_SAYINGS) != 0 {
        crate::gl!(
            (sWordData.r()).unlockedGroupIds[{
                let t6 = crate::gl!((sWordData.r()).numUnlockedGroups);
                crate::gl!((sWordData.r()).numUnlockedGroups += 1);
                t6
            }] = EC_GROUP_TRENDY_SAYING as u16
        );
    }
    if IsNationalPokedexEnabled() != 0 {
        crate::gl!(
            (sWordData.r()).unlockedGroupIds[{
                let t7 = crate::gl!((sWordData.r()).numUnlockedGroups);
                crate::gl!((sWordData.r()).numUnlockedGroups += 1);
                t7
            }] = EC_GROUP_POKEMON_NATIONAL as u16
        );
    }
}
fn GetNumUnlockedEasyChatGroups() -> u8 {
    crate::gl!((sWordData.r()).numUnlockedGroups) as u8
}
fn GetUnlockedEasyChatGroupId(index: u8) -> u8 {
    if index as u16 >= crate::gl!((sWordData.r()).numUnlockedGroups) {
        return EC_NUM_GROUPS;
    } else {
        return crate::gl!((sWordData.r()).unlockedGroupIds[index]) as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn BufferEasyChatWordGroupName<'a>(
    dest: crate::global::Loan<'a, u8>,
    groupId: u8,
    totalChars: u16,
) -> crate::global::Loan<'a, u8> {
    let mut str: crate::global::Loan<'_, u8> =
        StringCopy(dest, sEasyChatGroupNamePointers[groupId]);
    for i in ((str.ptr() as usize).wrapping_sub(dest.ptr() as usize) as i32 as u16)..totalChars {
        *str = CHAR_SPACE;
        str = str.at(1);
    }
    *str = EOS;
    str
}
fn GetEasyChatWordGroupName(groupId: u8) -> crate::global::Link<u8> {
    sEasyChatGroupNamePointers[groupId]
}
fn CopyEasyChatWordPadded<'a>(
    dest: crate::global::Loan<'a, u8>,
    easyChatWord: u16,
    totalChars: u16,
) -> crate::global::Loan<'a, u8> {
    let mut str: crate::global::Loan<'_, u8> = CopyEasyChatWord(dest, easyChatWord);
    for i in ((str.ptr() as usize).wrapping_sub(dest.ptr() as usize) as i32 as u16)..totalChars {
        *str = CHAR_SPACE;
        str = str.at(1);
    }
    *str = EOS;
    str
}
fn SetUnlockedWordsByAlphabet() {
    let mut j: i32 = 0;
    let mut numWords: i32 = 0;
    let mut words: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut numToProcess: u16 = 0;
    let mut index: i32 = 0;
    for i in 0..EC_NUM_ALPHABET_GROUPS {
        numWords = gEasyChatWordsByLetterPointers[i].numWords;
        words = gEasyChatWordsByLetterPointers[i].words;
        crate::gl!((sWordData.r()).numUnlockedAlphabetWords[i] = 0);
        index = 0;
        j = 0;
        while j < numWords {
            if *words == EC_EMPTY_WORD {
                words = words.at(1);
                numToProcess = *words;
                words = words.at(1);
                j += 1 + numToProcess as i32;
            } else {
                numToProcess = 1;
            }
            for k in 0..(numToProcess as i32) {
                if IsEasyChatWordUnlocked(*words.at(k)) != 0 {
                    crate::gl!(
                        (sWordData.r()).unlockedAlphabetWords[i][{
                            let t1 = index;
                            index += 1;
                            t1
                        }] = *words.at(k)
                    );
                    crate::gl!((sWordData.r()).numUnlockedAlphabetWords[i] += 1);
                    break;
                }
            }
            words = words.at(numToProcess);
            j += 1;
        }
    }
}
fn SetSelectedWordGroup(inAlphabetMode: u32, groupId: u16) {
    if inAlphabetMode == 0 {
        crate::gl!((sWordData.r()).numSelectedGroupWords = SetSelectedWordGroup_GroupMode(groupId));
    } else {
        crate::gl!(
            (sWordData.r()).numSelectedGroupWords = SetSelectedWordGroup_AlphabetMode(groupId)
        );
    }
}
fn GetWordFromSelectedGroup(index: u16) -> u16 {
    if index >= crate::gl!((sWordData.r()).numSelectedGroupWords) {
        return EC_EMPTY_WORD;
    } else {
        return crate::gl!((sWordData.r()).selectedGroupWords[index]);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetNumWordsInSelectedGroup() -> u16 {
    crate::gl!((sWordData.r()).numSelectedGroupWords)
}
fn SetSelectedWordGroup_GroupMode(groupId: u16) -> u16 {
    let mut totalWords: i32 = 0;
    let mut list: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut wordInfo: crate::global::Loan<'_, EasyChatWordInfo> = crate::global::Link::NULL;
    let numWords: u16 = gEasyChatGroups[groupId].numWords;
    if groupId == EC_GROUP_POKEMON as u16
        || groupId == EC_GROUP_POKEMON_NATIONAL as u16
        || groupId == EC_GROUP_MOVE_1 as u16
        || groupId == EC_GROUP_MOVE_2 as u16
    {
        list = {
            /* SAFETY: the game is the only user, as in C. */
            gEasyChatGroups[groupId].wordData.valueList()
        };
        totalWords = 0;
        for i in 0..(numWords as u32) {
            if IsEasyChatIndexAndGroupUnlocked(*list.at(i), groupId as u8) != 0 {
                crate::gl!(
                    (sWordData.r()).selectedGroupWords[{
                        let t1 = totalWords;
                        totalWords += 1;
                        t1
                    }] = (groupId & 127) << 9 | *list.at(i) & 511
                );
            }
        }
        return totalWords as u16;
    } else {
        wordInfo = {
            /* SAFETY: the game is the only user, as in C. */
            gEasyChatGroups[groupId].wordData.words()
        };
        totalWords = 0;
        for i in 0..(numWords as u32) {
            let alphabeticalOrder: u16 = (*wordInfo.at(i)).alphabeticalOrder as u16;
            if IsEasyChatIndexAndGroupUnlocked(alphabeticalOrder, groupId as u8) != 0 {
                crate::gl!(
                    (sWordData.r()).selectedGroupWords[{
                        let t2 = totalWords;
                        totalWords += 1;
                        t2
                    }] = (groupId & 127) << 9 | alphabeticalOrder & 511
                );
            }
        }
        return totalWords as u16;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetSelectedWordGroup_AlphabetMode(groupId: u16) -> u16 {
    let mut i: u16 = 0;
    let mut totalWords: u16 = 0;
    while i < crate::gl!((sWordData.r()).numUnlockedAlphabetWords[groupId]) {
        crate::gl!(
            (sWordData.r()).selectedGroupWords[{
                let t1 = totalWords;
                totalWords += 1;
                t1
            }] = crate::gl!((sWordData.r()).unlockedAlphabetWords[groupId][i])
        );
        i += 1;
    }
    totalWords
}
fn IsEasyChatGroupUnlocked2(groupId: u8) -> u8 {
    for i in 0..(crate::gl!((sWordData.r()).numUnlockedGroups) as i32) {
        if crate::gl!((sWordData.r()).unlockedGroupIds[i]) == groupId as u16 {
            return TRUE;
        }
    }
    FALSE
}
fn IsEasyChatIndexAndGroupUnlocked(wordIndex: u16, groupId: u8) -> u8 {
    match groupId {
        EC_GROUP_POKEMON => {
            return GetSetPokedexFlag(SpeciesToNationalPokedexNum(wordIndex), FLAG_GET_SEEN) as u8;
        }
        EC_GROUP_POKEMON_NATIONAL => {
            if IsRestrictedWordSpecies(wordIndex) != 0 {
                GetSetPokedexFlag(SpeciesToNationalPokedexNum(wordIndex), FLAG_GET_SEEN);
            }
            return TRUE;
        }
        EC_GROUP_MOVE_1 | EC_GROUP_MOVE_2 => {
            return TRUE;
        }
        EC_GROUP_TRENDY_SAYING => {
            return IsTrendySayingUnlocked(wordIndex as u8);
        }
        _ => {
            return crate::gl!((gEasyChatGroups[groupId].wordData.words.at(wordIndex).r()).enabled)
                as u8;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IsRestrictedWordSpecies(species: u16) -> i32 {
    for i in 0..1u32 {
        if sRestrictedWordSpecies[i] == species {
            return TRUE as i32;
        }
    }
    FALSE as i32
}
fn IsEasyChatWordUnlocked(easyChatWord: u16) -> u8 {
    let groupId: u8 = (easyChatWord >> 9) as u8;
    let index: u32 = easyChatWord as u32 & 511;
    if IsEasyChatGroupUnlocked2(groupId) == 0 {
        return FALSE;
    } else {
        return IsEasyChatIndexAndGroupUnlocked(index as u16, groupId);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn InitializeEasyChatWordArray(mut words: crate::global::Loan<'_, u16>, length: u16) {
    let mut i: u16 = length - 1;
    while i != EC_EMPTY_WORD {
        *({
            let t1 = words;
            words = words.at(1);
            t1
        }) = EC_EMPTY_WORD;
        i -= 1;
    }
}
pub fn InitQuestionnaireWords() {
    let words: crate::global::Loan<'_, u16> = GetQuestionnaireWordsPtr();
    for i in 0..NUM_QUESTIONNAIRE_WORDS {
        *words.at(i) = EC_EMPTY_WORD;
    }
}
pub fn IsEasyChatAnswerUnlocked(easyChatWord: i32) -> u32 {
    let groupId: i32 = easyChatWord >> 9;
    let mask: i32 = EC_MASK_GROUP;
    let index: i32 = easyChatWord & 511;
    if IsEasyChatGroupUnlocked(groupId as u8 & mask as u8) == 0 {
        return FALSE as u32;
    } else {
        return IsEasyChatIndexAndGroupUnlocked(index as u16, groupId as u8 & mask as u8) as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
