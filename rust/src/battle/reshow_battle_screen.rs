//! Rebuilds the battle screen after a menu (bag, party, summary) covered it:
//! backgrounds, battler and healthbox sprites, then fades back in. One step
//! per frame, driven by `gBattleScripting.reshowMainState`.

use crate::agb_main::SetHBlankCallback;
use crate::agb_main::SetVBlankCallback;
use crate::battle_anim_mons::GetBattlerAtPosition;
use crate::battle_anim_mons::GetBattlerPosition;
use crate::battle_anim_mons::GetBattlerSide;
use crate::battle_anim_mons::GetBattlerSpriteCoord;
use crate::battle_anim_mons::GetBattlerSpriteDefault_Y;
use crate::battle_anim_mons::GetBattlerSpriteSubpriority;
use crate::battle_anim_mons::GetSubstituteSpriteDefault_Y;
use crate::battle_anim_mons::IsDoubleBattle;
use crate::battle_bg::BattleInitBgsAndWindows;
use crate::battle_bg::LoadBattleTextboxAndBackground;
use crate::battle_controller_player::ActionSelectionCreateCursorAt;
use crate::battle_gfx_sfx_util::BattleLoadAllHealthBoxesGfx;
use crate::battle_gfx_sfx_util::BattleLoadSubstituteOrMonSpriteGfx;
use crate::battle_gfx_sfx_util::ClearSpritesHealthboxAnimData;
use crate::battle_gfx_sfx_util::DecompressTrainerBackPic;
use crate::battle_gfx_sfx_util::FillAroundBattleWindows;
use crate::battle_gfx_sfx_util::LoadAndCreateEnemyShadowSprites;
use crate::battle_gfx_sfx_util::SetBattlerShadowSpriteCallback;
use crate::battle_interface::CreateBattlerHealthboxSprites;
use crate::battle_interface::CreateSafariPlayerHealthboxSprites;
use crate::battle_interface::DummyBattleInterfaceFunc;
use crate::battle_interface::InitBattlerHealthboxCoords;
use crate::battle_interface::SetHealthboxSpriteInvisible;
use crate::battle_interface::SetHealthboxSpriteVisible;
use crate::battle_main::BattleMainCB2;
use crate::battle_main::VBlankCB_Battle;
use crate::battle_main::{
    gBattle_BG0_X, gBattle_BG0_Y, gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG2_X, gBattle_BG2_Y,
    gBattle_BG3_X, gBattle_BG3_Y, gBattleTypeFlags, gBattlerInMenuId, gBattlersCount,
};
use crate::bg::{SetBgAttribute, ShowBg};
use crate::ffi::{
    CpuFastSet, GetMonData2, MainCallback, POKEMON_SIZE, set_oam_palette_num, set_sprite_callback,
    sprite, sprite_data,
};
use crate::gpu_regs::SetGpuReg;
use crate::link::{gReceivedRemoteLinkPlayers, gWirelessCommType};
use crate::link_rfu_3::CreateWirelessStatusIndicatorSprite;
use crate::link_rfu_3::LoadWirelessStatusIndicatorSpriteGfx;
use crate::load_save::gSaveBlock2Ptr;
use crate::palette::BeginHardwarePaletteFade;
use crate::palette::ResetPaletteFade;
use crate::pokemon::SetMultiuseSpriteTemplateToPokemon;
use crate::pokemon::SetMultiuseSpriteTemplateToTrainerBack;
use crate::scanline_effect::ScanlineEffect_Clear;
use crate::sprite::gReservedSpritePaletteCount;
use crate::sprite::{
    CreateSprite, FreeAllSpritePalettes, ResetSpriteData, SpriteCallbackDummy, StartSpriteAnim,
};

const REG_OFFSET_MOSAIC: u8 = 0x4c;
const REG_BG1CNT: usize = 0x0400_000a;
const REG_BG2CNT: usize = 0x0400_000c;
/// `vBgCnt.charBaseBlock`: bits 2-3.
const BGCNT_CHAR_BASE_MASK: u16 = 0x000c;
const VRAM: usize = 0x0600_0000;
const VRAM_SIZE: u32 = 0x1_8000;
const BG_ATTR_CHARBASEINDEX: u8 = 1;
const MAX_BATTLERS_COUNT: u8 = 4;

const B_SIDE_PLAYER: u8 = 0;
const B_POSITION_PLAYER_LEFT: u8 = 0;
const B_POSITION_OPPONENT_LEFT: u8 = 1;
const B_POSITION_PLAYER_RIGHT: u8 = 2;
const B_POSITION_OPPONENT_RIGHT: u8 = 3;
const BATTLE_TYPE_SAFARI: u32 = 0x80;
const BATTLE_TYPE_WALLY_TUTORIAL: u32 = 0x200;
const TRAINER_BACK_PIC_WALLY: u16 = 6;
const SPECIES_CASTFORM: u16 = 0x181;
const BATTLER_COORD_X_2: u8 = 2;
const HEALTHBOX_ALL: u8 = 0;
const HEALTHBOX_SAFARI_ALL_TEXT: u8 = 0x0a;
const MON_DATA_SPECIES: i32 = 0x0b;
const MON_DATA_HP: i32 = 0x39;

const SCRIPTING_RESHOW_MAIN_STATE: usize = 0x21;
const SCRIPTING_RESHOW_HELPER_STATE: usize = 0x22;
/// `gPaletteFade.bufferTransferDisabled`: byte 8, bit 7.
const PALETTE_FADE_BUFFER_TRANSFER_BYTE: usize = 8;
const PALETTE_FADE_BUFFER_TRANSFER_BIT: u8 = 0x80;
/// `struct BattleSpriteInfo`: flags halfword, then `transformSpecies`.
const SPRITE_INFO_SIZE: usize = 4;
const SPRITE_INFO_INVISIBLE: u8 = 0x1;
const SPRITE_INFO_BEHIND_SUBSTITUTE: u8 = 0x4;
const SPRITE_INFO_TRANSFORM_SPECIES: usize = 2;
const SB2_PLAYER_GENDER: usize = 8;
/// `struct MonCoords { u8 size; u8 y_offset; }`, padded to four bytes.
const MON_COORDS_SIZE: usize = 4;
const SPRITE_ANIMS: usize = 0x08;
const SPRITE_FLAGS0: usize = 0x3e;
const SPRITE_INVISIBLE: u8 = 0x04;

/// `SetMainCallback2` with this module's view of its types.
#[inline]
fn SetMainCallback2(a0: MainCallback) {
    {
        crate::agb_main::SetMainCallback2(Some(a0));
    }
}
/// `BattleLoadOpponentMonSpriteGfx` with this module's view of its types.
#[inline]
fn BattleLoadOpponentMonSpriteGfx(a0: crate::global::Loan<'_, u8>, a1: u8) {
    {
        crate::battle_gfx_sfx_util::BattleLoadOpponentMonSpriteGfx(a0.seen(), a1);
    }
}
/// `BattleLoadPlayerMonSpriteGfx` with this module's view of its types.
#[inline]
fn BattleLoadPlayerMonSpriteGfx(a0: crate::global::Loan<'_, u8>, a1: u8) {
    {
        crate::battle_gfx_sfx_util::BattleLoadPlayerMonSpriteGfx(a0.seen(), a1);
    }
}
/// `UpdateHealthboxAttribute` with this module's view of its types.
#[inline]
fn UpdateHealthboxAttribute(a0: u8, a1: crate::global::Link<u8>, a2: u8) {
    {
        crate::battle_interface::UpdateHealthboxAttribute(a0, a1.seen(), a2);
    }
}

#[inline]
fn scripting(offset: usize) -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattleScripting;))
        .cast::<u8>()
        .add(offset)
}

#[inline]
fn battle_type_has(flag: u32) -> bool {
    let flags = { gBattleTypeFlags.get() };
    flags & flag != 0
}

#[inline]
fn set_buffer_transfer_disabled(disabled: bool) {
    let byte = {
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPaletteFade;))
            .cast::<u8>()
            .add(PALETTE_FADE_BUFFER_TRANSFER_BYTE)
    };
    let value = { byte.read_volatile() };
    let value = if disabled {
        value | PALETTE_FADE_BUFFER_TRANSFER_BIT
    } else {
        value & !PALETTE_FADE_BUFFER_TRANSFER_BIT
    };
    {
        byte.write_volatile(value)
    };
}

/// `&gBattleSpritesDataPtr->battlerData[battler]`
#[inline]
fn sprite_info(battler: u8) -> crate::global::Rom<u8> {
    let data = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw const (*(crate::battle_main::gBattleSpritesDataPtr
                .as_ptr()
                .cast_const())
            .cast::<*const *const u8>()))
                .read()
        }
    };
    let battler_data = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            data.read()
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(battler_data.add(usize::from(battler) * SPRITE_INFO_SIZE))
        }
    }
}

#[inline]
fn behind_substitute(battler: u8) -> bool {
    let flags = { sprite_info(battler).get() };
    flags & SPRITE_INFO_BEHIND_SUBSTITUTE != 0
}

#[inline]
fn party_index(battler: u8) -> usize {
    usize::from({
        (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattlerPartyIndexes;))
            .cast::<[u16; 4]>())[usize::from(battler) % 4]
    })
}

#[inline]
fn battler_mon(battler: u8, enemy: bool) -> crate::global::Link<u8> {
    let party = if enemy {
        crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gEnemyParty;))
            .cast::<u8>()
            .cast::<u8>()
    } else {
        crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gPlayerParty;))
            .cast::<u8>()
            .cast::<u8>()
    };
    party.add(party_index(battler) * POKEMON_SIZE)
}

#[inline]
fn player_gender() -> u8 {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (gSaveBlock2Ptr.as_ptr().cast_const())
                .read()
                .cast::<u8>()
                .add(SB2_PLAYER_GENDER)
                .read()
        }
    }
}

#[unsafe(no_mangle)]
pub fn ReshowBattleScreenDummy() {}

#[unsafe(no_mangle)]
pub fn ReshowBattleScreenAfterMenu() {
    {
        set_buffer_transfer_disabled(true)
    };
    {
        SetHBlankCallback(None)
    };
    {
        SetVBlankCallback(None)
    };
    {
        SetGpuReg(REG_OFFSET_MOSAIC, 0)
    };
    {
        scripting(SCRIPTING_RESHOW_MAIN_STATE).write(0)
    };
    {
        scripting(SCRIPTING_RESHOW_HELPER_STATE).write(0)
    };
    {
        SetMainCallback2(cb2_reshow_battle_screen_after_menu)
    };
}

fn cb2_reshow_battle_screen_after_menu() {
    let main_state = { scripting(SCRIPTING_RESHOW_MAIN_STATE) };
    let helper_state = { scripting(SCRIPTING_RESHOW_HELPER_STATE) };
    let step_back = || main_state.write(main_state.read().wrapping_sub(1));

    match { main_state.read() } {
        0 => {
            ScanlineEffect_Clear();
            BattleInitBgsAndWindows();
            SetBgAttribute(1, BG_ATTR_CHARBASEINDEX, 0);
            SetBgAttribute(2, BG_ATTR_CHARBASEINDEX, 0);
            for bg in 0..4 {
                ShowBg(bg);
            }
            ResetPaletteFade();
            for register in [
                gBattle_BG0_X.as_ptr(),
                gBattle_BG0_Y.as_ptr(),
                gBattle_BG1_X.as_ptr(),
                gBattle_BG1_Y.as_ptr(),
                gBattle_BG2_X.as_ptr(),
                gBattle_BG2_Y.as_ptr(),
                gBattle_BG3_X.as_ptr(),
                gBattle_BG3_Y.as_ptr(),
            ] {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    register.write(0)
                };
            }
        }
        1 => {
            // CpuFastFill(0, VRAM, VRAM_SIZE)
            let zero = 0u32;
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    CpuFastSet(
                        (&raw const zero).cast(),
                        VRAM as *mut _,
                        (1 << 24) | (VRAM_SIZE / 4),
                    )
                }
            };
        }
        2 => LoadBattleTextboxAndBackground(),
        3 => ResetSpriteData(),
        4 => {
            {
                FreeAllSpritePalettes()
            };
            {
                crate::global::Loan::to(&gReservedSpritePaletteCount).write(MAX_BATTLERS_COUNT)
            };
        }
        5 => ClearSpritesHealthboxAnimData(),
        6 => {
            if { BattleLoadAllHealthBoxesGfx(helper_state.read()) } != 0 {
                {
                    helper_state.write(0)
                };
            } else {
                helper_state.write(helper_state.read().wrapping_add(1));
                step_back();
            }
        }
        state @ 7..=10 => {
            if !{ load_battler_sprite_gfx(state - 7) } {
                step_back();
            }
        }
        state @ 11..=14 => create_battler_sprite(state - 11),
        state @ 15..=18 => create_healthbox_sprite(state - 15),
        19 => reshow_shadows_and_cursor(),
        _ => {
            {
                SetVBlankCallback(Some(VBlankCB_Battle))
            };
            {
                clear_battle_bg_cnt_base_blocks()
            };
            {
                BeginHardwarePaletteFade(0xff, 0, 0x10, 0, 1)
            };
            {
                set_buffer_transfer_disabled(false)
            };
            {
                SetMainCallback2(BattleMainCB2)
            };
            {
                FillAroundBattleWindows()
            };
        }
    }
    main_state.write(main_state.read().wrapping_add(1));
}

fn reshow_shadows_and_cursor() {
    {
        LoadAndCreateEnemyShadowSprites()
    };
    let mut positions = [B_POSITION_OPPONENT_LEFT, B_POSITION_OPPONENT_RIGHT].into_iter();
    let count = if { IsDoubleBattle() } != 0 { 2 } else { 1 };
    for position in positions.by_ref().take(count) {
        let opponent = { GetBattlerAtPosition(position) };
        let species = { GetMonData2((battler_mon(opponent, true)).ptr(), MON_DATA_SPECIES) } as u16;
        {
            SetBattlerShadowSpriteCallback(opponent, species)
        };
    }
    let menu_battler = usize::from(gBattlerInMenuId.get()) % 4;
    {
        ActionSelectionCreateCursorAt(
            (*crate::global::Loan::to(
                crate::gl!(&@at crate::battle_main::gActionSelectionCursor;),
            )
            .cast::<[u8; 4]>())[menu_battler],
            0,
        )
    };
    let wireless = { gWirelessCommType.get() } != 0;
    if wireless && { gReceivedRemoteLinkPlayers.get() } != 0 {
        {
            LoadWirelessStatusIndicatorSpriteGfx()
        };
        {
            CreateWirelessStatusIndicatorSprite(0, 0)
        };
    }
}

fn clear_battle_bg_cnt_base_blocks() {
    for register in [REG_BG1CNT, REG_BG2CNT] {
        let register = register as *mut u16;
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                register.write_volatile(register.read_volatile() & !BGCNT_CHAR_BASE_MASK)
            }
        };
    }
}

fn load_battler_sprite_gfx(battler: u8) -> bool {
    if battler >= { gBattlersCount.get() } {
        return true;
    }
    if { GetBattlerSide(battler) } != B_SIDE_PLAYER {
        if !{ behind_substitute(battler) } {
            {
                BattleLoadOpponentMonSpriteGfx(battler_mon(battler, true), battler)
            };
        } else {
            {
                BattleLoadSubstituteOrMonSpriteGfx(battler, 0)
            };
        }
    // These check the battler id where they mean the position, as in the original.
    } else if battle_type_has(BATTLE_TYPE_SAFARI) && battler == B_POSITION_PLAYER_LEFT {
        {
            DecompressTrainerBackPic(u16::from(player_gender()), battler)
        };
    } else if battle_type_has(BATTLE_TYPE_WALLY_TUTORIAL) && battler == B_POSITION_PLAYER_LEFT {
        {
            DecompressTrainerBackPic(TRAINER_BACK_PIC_WALLY, battler)
        };
    } else if !{ behind_substitute(battler) } {
        {
            BattleLoadPlayerMonSpriteGfx(battler_mon(battler, false), battler)
        };
    } else {
        {
            BattleLoadSubstituteOrMonSpriteGfx(battler, 0)
        };
    }
    {
        scripting(SCRIPTING_RESHOW_HELPER_STATE).write(0)
    };
    true
}

fn finish_battler_sprite(battler: u8) -> crate::global::Link<u8> {
    let id = {
        (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattlerSpriteIds;))
            .cast::<[u8; 4]>())[usize::from(battler) % 4]
    };
    let s = { sprite(usize::from(id)) };
    {
        set_oam_palette_num(s, battler)
    };
    {
        set_sprite_callback(s, SpriteCallbackDummy)
    };
    {
        sprite_data(s, 0).write(i16::from(battler))
    };
    s
}

/// A trainer back sprite at x 0x50, lowered by how short the picture is.
fn create_trainer_back_sprite(battler: u8, pic_id: u16) {
    {
        SetMultiuseSpriteTemplateToTrainerBack(pic_id, GetBattlerPosition(B_POSITION_PLAYER_LEFT))
    };
    let coords = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw const (*crate::c::view::<u8, _>(
                &crate::data::data_tables::gTrainerBackPicCoords,
            )))
                .add(usize::from(pic_id) * MON_COORDS_SIZE)
        }
    };
    let size = i16::from({
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            coords.read()
        }
    });
    let y = (8 - size) * 4 + 80;
    let id = {
        CreateSprite(
            crate::global::View::of_cell(&crate::pokemon::gMultiuseSpriteTemplate),
            0x50,
            y,
            GetBattlerSpriteSubpriority(0),
        )
    };
    (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattlerSpriteIds;))
        .cast::<[u8; 4]>())[usize::from(battler) % 4] = id;
    {
        finish_battler_sprite(battler)
    };
}

fn create_mon_sprite(battler: u8, enemy: bool, y: u8) -> bool {
    let mon = { battler_mon(battler, enemy) };
    if { GetMonData2(mon.ptr(), MON_DATA_HP) } == 0 {
        return false;
    }
    let species = { GetMonData2(mon.ptr(), MON_DATA_SPECIES) } as u16;
    {
        SetMultiuseSpriteTemplateToPokemon(species, GetBattlerPosition(battler))
    };
    let id = {
        CreateSprite(
            crate::global::View::of_cell(&crate::pokemon::gMultiuseSpriteTemplate),
            i16::from(GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2)),
            i16::from(y),
            GetBattlerSpriteSubpriority(battler),
        )
    };
    (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattlerSpriteIds;))
        .cast::<[u8; 4]>())[usize::from(battler) % 4] = id;
    let s = { finish_battler_sprite(battler) };
    let species_again = { GetMonData2(mon.ptr(), MON_DATA_SPECIES) };
    {
        sprite_data(s, 2).write(species_again as i16)
    };
    StartSpriteAnim(
        s.seen(),
        (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattleMonForms;))
            .cast::<[u8; 4]>())[usize::from(battler) % 4],
    );
    let transform = {
        sprite_info(battler)
            .at(SPRITE_INFO_TRANSFORM_SPECIES)
            .cast::<u16>()
            .get()
    };
    if transform == SPECIES_CASTFORM {
        let anims = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                (&raw const (*(&raw const crate::data::data_tables::gMonFrontAnimsPtrTable)
                    .cast::<[*const u8; 1]>()))
                    .cast::<crate::global::Rom<u8>>()
                    .add(usize::from(SPECIES_CASTFORM))
                    .read()
            }
        };
        {
            s.add(SPRITE_ANIMS)
                .cast::<crate::global::Rom<u8>>()
                .write(anims)
        };
    }
    true
}

fn create_battler_sprite(battler: u8) {
    if battler >= { gBattlersCount.get() } {
        return;
    }
    let y = if behind_substitute(battler) {
        GetSubstituteSpriteDefault_Y(battler)
    } else {
        GetBattlerSpriteDefault_Y(battler)
    };

    if { GetBattlerSide(battler) } != B_SIDE_PLAYER {
        if !{ create_mon_sprite(battler, true, y) } {
            return;
        }
    } else if battle_type_has(BATTLE_TYPE_SAFARI) && battler == B_POSITION_PLAYER_LEFT {
        {
            create_trainer_back_sprite(battler, u16::from(player_gender()))
        };
    } else if battle_type_has(BATTLE_TYPE_WALLY_TUTORIAL) && battler == B_POSITION_PLAYER_LEFT {
        {
            create_trainer_back_sprite(battler, TRAINER_BACK_PIC_WALLY)
        };
    } else if !{ create_mon_sprite(battler, false, y) } {
        return;
    }

    let id = {
        (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattlerSpriteIds;))
            .cast::<[u8; 4]>())[usize::from(battler) % 4]
    };
    let s = { sprite(usize::from(id)) };
    let invisible = { sprite_info(battler).get() } & SPRITE_INFO_INVISIBLE != 0;
    let flags = { s.add(SPRITE_FLAGS0).read() };
    let flags = if invisible {
        flags | SPRITE_INVISIBLE
    } else {
        flags & !SPRITE_INVISIBLE
    };
    {
        s.add(SPRITE_FLAGS0).write(flags)
    };
}

fn create_healthbox_sprite(battler: u8) {
    if battler >= { gBattlersCount.get() } {
        return;
    }
    let safari = battle_type_has(BATTLE_TYPE_SAFARI);
    let healthbox = if safari && battler == B_POSITION_PLAYER_LEFT {
        CreateSafariPlayerHealthboxSprites()
    } else if battle_type_has(BATTLE_TYPE_WALLY_TUTORIAL) && battler == B_POSITION_PLAYER_LEFT {
        return;
    } else {
        CreateBattlerHealthboxSprites(battler)
    };

    (*crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gHealthboxSpriteIds;))
        .cast::<[u8; 4]>())[usize::from(battler) % 4] = healthbox;
    {
        InitBattlerHealthboxCoords(battler)
    };
    {
        SetHealthboxSpriteVisible(healthbox)
    };

    let enemy = { GetBattlerSide(battler) } != B_SIDE_PLAYER;
    let element = if !enemy && safari {
        HEALTHBOX_SAFARI_ALL_TEXT
    } else {
        HEALTHBOX_ALL
    };
    {
        UpdateHealthboxAttribute(healthbox, battler_mon(battler, enemy), element)
    };

    let position = { GetBattlerPosition(battler) };
    let right = position == B_POSITION_OPPONENT_RIGHT || position == B_POSITION_PLAYER_RIGHT;
    {
        DummyBattleInterfaceFunc(healthbox, u8::from(right))
    };

    if (enemy || !safari) && { GetMonData2((battler_mon(battler, enemy)).ptr(), MON_DATA_HP) } == 0
    {
        {
            SetHealthboxSpriteInvisible(healthbox)
        };
    }
}
