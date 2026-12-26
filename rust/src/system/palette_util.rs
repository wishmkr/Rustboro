//! Translated from `src/palette_util.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::palette::gPaletteFade;
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;

pub fn RouletteFlash_Reset(flash: &crate::global::Global<RouletteFlashUtil>) {
    crate::gl!(flash.enabled = 0);
    crate::gl!(flash.flags = 0);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&flash.palettes)).cast::<u8>(),
        0,
        192,
    );
}
pub fn RouletteFlash_Add(
    flash: &crate::global::Global<RouletteFlashUtil>,
    id: u8,
    settings: &crate::global::Global<RouletteFlashSettings>,
) -> u8 {
    if id >= 16 || crate::gl!(flash.palettes[id].available()) != 0 {
        return 0xFF;
    }
    crate::gl!(flash.palettes[id].settings.color = crate::gl!(settings.color));
    crate::gl!(flash.palettes[id].settings.paletteOffset = crate::gl!(settings.paletteOffset));
    crate::gl!(flash.palettes[id].settings.numColors = crate::gl!(settings.numColors));
    crate::gl!(flash.palettes[id].settings.delay = crate::gl!(settings.delay));
    crate::gl!(flash.palettes[id].settings.unk6 = crate::gl!(settings.unk6));
    crate::gl!(
        flash.palettes[id]
            .settings
            .set_numFadeCycles(crate::gl!(settings.numFadeCycles()))
    );
    crate::gl!(
        flash.palettes[id]
            .settings
            .set_unk7_5(crate::gl!(settings.unk7_5()))
    );
    crate::gl!(
        flash.palettes[id]
            .settings
            .set_colorDeltaDir(crate::gl!(settings.colorDeltaDir()))
    );
    crate::gl!(flash.palettes[id].set_state(0));
    crate::gl!(flash.palettes[id].set_available(TRUE));
    crate::gl!(flash.palettes[id].fadeCycleCounter = 0);
    crate::gl!(flash.palettes[id].delayCounter = 0);
    if crate::gl!(flash.palettes[id].settings.colorDeltaDir()) < 0 {
        crate::gl!(flash.palettes[id].colorDelta = -1);
    } else {
        crate::gl!(flash.palettes[id].colorDelta = 1);
    }
    id
}
fn RouletteFlash_Remove(flash: &crate::global::Global<RouletteFlashUtil>, id: u8) -> u8 {
    if id >= 16 {
        return 0xFF;
    }
    if crate::gl!(flash.palettes[id].available()) == 0 {
        return 0xFF;
    }
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&flash.palettes[id])).cast::<u8>(),
        0,
        12,
    );
    id
}
fn RouletteFlash_FadePalette(pal: &crate::global::Global<RouletteFlashPalette>) -> u8 {
    let mut returnval: u8 = 0;
    let mut i: u8 = 0;
    while i < crate::gl!(pal.settings.numColors) {
        let faded: &crate::global::Global<PlttData> = crate::global::cell({
            let gl_i0 = crate::gl!(pal.settings.paletteOffset) as i32 + i as i32;
            crate::gl!(&raw gPlttBufferFaded[gl_i0])
        }
            as *mut PlttData);
        let unfaded: &crate::global::Global<PlttData> = crate::global::cell({
            let gl_i1 = crate::gl!(pal.settings.paletteOffset) as i32 + i as i32;
            crate::gl!(&raw gPlttBufferUnfaded[gl_i1])
        }
            as *mut PlttData);
        match crate::gl!(pal.state()) {
            1 => {
                if crate::gl!(faded.r()) as i32 + crate::gl!(pal.colorDelta) as i32 >= 0
                    && (crate::gl!(faded.r()) as i32 + crate::gl!(pal.colorDelta) as i32) < 32
                {
                    crate::gl!(
                        faded.set_r(crate::gl!(faded.r()) + crate::gl!(pal.colorDelta) as u16)
                    );
                }
                if crate::gl!(faded.g()) as i32 + crate::gl!(pal.colorDelta) as i32 >= 0
                    && (crate::gl!(faded.g()) as i32 + crate::gl!(pal.colorDelta) as i32) < 32
                {
                    crate::gl!(
                        faded.set_g(crate::gl!(faded.g()) + crate::gl!(pal.colorDelta) as u16)
                    );
                }
                if crate::gl!(faded.b()) as i32 + crate::gl!(pal.colorDelta) as i32 >= 0
                    && (crate::gl!(faded.b()) as i32 + crate::gl!(pal.colorDelta) as i32) < 32
                {
                    crate::gl!(
                        faded.set_b(crate::gl!(faded.b()) + crate::gl!(pal.colorDelta) as u16)
                    );
                }
            }
            2 => {
                if crate::gl!(pal.colorDelta) < 0 {
                    if crate::gl!(faded.r()) as i32 + crate::gl!(pal.colorDelta) as i32
                        >= crate::gl!(unfaded.r()) as i32
                    {
                        crate::gl!(
                            faded.set_r(crate::gl!(faded.r()) + crate::gl!(pal.colorDelta) as u16)
                        );
                    }
                    if crate::gl!(faded.g()) as i32 + crate::gl!(pal.colorDelta) as i32
                        >= crate::gl!(unfaded.g()) as i32
                    {
                        crate::gl!(
                            faded.set_g(crate::gl!(faded.g()) + crate::gl!(pal.colorDelta) as u16)
                        );
                    }
                    if crate::gl!(faded.b()) as i32 + crate::gl!(pal.colorDelta) as i32
                        >= crate::gl!(unfaded.b()) as i32
                    {
                        crate::gl!(
                            faded.set_b(crate::gl!(faded.b()) + crate::gl!(pal.colorDelta) as u16)
                        );
                    }
                } else {
                    if crate::gl!(faded.r()) as i32 + crate::gl!(pal.colorDelta) as i32
                        <= crate::gl!(unfaded.r()) as i32
                    {
                        crate::gl!(
                            faded.set_r(crate::gl!(faded.r()) + crate::gl!(pal.colorDelta) as u16)
                        );
                    }
                    if crate::gl!(faded.g()) as i32 + crate::gl!(pal.colorDelta) as i32
                        <= crate::gl!(unfaded.g()) as i32
                    {
                        crate::gl!(
                            faded.set_g(crate::gl!(faded.g()) + crate::gl!(pal.colorDelta) as u16)
                        );
                    }
                    if crate::gl!(faded.b()) as i32 + crate::gl!(pal.colorDelta) as i32
                        <= crate::gl!(unfaded.b()) as i32
                    {
                        crate::gl!(
                            faded.set_b(crate::gl!(faded.b()) + crate::gl!(pal.colorDelta) as u16)
                        );
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    if ({
        let t1 = crate::gl!(pal.fadeCycleCounter);
        crate::gl!(pal.fadeCycleCounter += 1);
        t1
    }) as u32
        != crate::gl!(pal.settings.numFadeCycles()) as u32
    {
        returnval = 0;
    } else {
        crate::gl!(pal.fadeCycleCounter = 0);
        crate::gl!(pal.colorDelta *= -1);
        if crate::gl!(pal.state()) == 1 {
            crate::gl!(pal.set_state(crate::gl!(pal.state()) + 1));
        } else {
            crate::gl!(pal.set_state(crate::gl!(pal.state()) - 1));
        }
        returnval = 1;
    }
    returnval
}
fn RouletteFlash_FlashPalette(pal: &crate::global::Global<RouletteFlashPalette>) -> u8 {
    let mut i: u8 = 0;
    match crate::gl!(pal.state()) {
        1 => {
            while i < crate::gl!(pal.settings.numColors) {
                {
                    let gl_v = crate::gl!(pal.settings.color);
                    let gl_i2 = crate::gl!(pal.settings.paletteOffset) as i32 + i as i32;
                    crate::gl!(gPlttBufferFaded[gl_i2] = gl_v)
                };
                i += 1;
            }
            crate::gl!(pal.set_state(crate::gl!(pal.state()) + 1));
        }
        2 => {
            while i < crate::gl!(pal.settings.numColors) {
                {
                    let gl_v = {
                        let gl_i4 = crate::gl!(pal.settings.paletteOffset) as i32 + i as i32;
                        crate::gl!(gPlttBufferUnfaded[gl_i4])
                    };
                    let gl_i3 = crate::gl!(pal.settings.paletteOffset) as i32 + i as i32;
                    crate::gl!(gPlttBufferFaded[gl_i3] = gl_v)
                };
                i += 1;
            }
            crate::gl!(pal.set_state(crate::gl!(pal.state()) - 1));
        }
        _ => {}
    }
    1
}
pub fn RouletteFlash_Run(flash: &crate::global::Global<RouletteFlashUtil>) {
    if crate::gl!(flash.enabled) != 0 {
        for i in 0..16u8 {
            if shr_i32(crate::gl!(flash.flags) as i32, i as u32) & 1 != 0
                && ({
                    crate::gl!(flash.palettes[i].delayCounter -= 1);
                    crate::gl!(flash.palettes[i].delayCounter)
                }) == 255
            {
                if crate::gl!(flash.palettes[i].settings.color) as i32
                    & FLASHUTIL_USE_EXISTING_COLOR
                    != 0
                {
                    RouletteFlash_FadePalette(crate::gl!(&flash.palettes[i]));
                } else {
                    RouletteFlash_FlashPalette(crate::gl!(&flash.palettes[i]));
                }
                crate::gl!(
                    flash.palettes[i].delayCounter = crate::gl!(flash.palettes[i].settings.delay)
                );
            }
        }
    }
}
pub fn RouletteFlash_Enable(flash: &crate::global::Global<RouletteFlashUtil>, flags: u16) {
    crate::gl!(flash.enabled += 1);
    for i in 0..16u8 {
        if shr_i32(flags as i32, i as u32) & 1 != 0
            && crate::gl!(flash.palettes[i].available()) != 0
        {
            crate::gl!(flash.flags |= shl_i32(1, i as u32) as u16);
            crate::gl!(flash.palettes[i].set_state(1));
        }
    }
}
pub fn RouletteFlash_Stop(flash: &crate::global::Global<RouletteFlashUtil>, flags: u16) {
    for i in 0..16u8 {
        if shr_i32(crate::gl!(flash.flags) as i32, i as u32) & 1 != 0
            && crate::gl!(flash.palettes[i].available()) != 0
            && shr_i32(flags as i32, i as u32) & 1 != 0
        {
            let offset: u32 = crate::gl!(flash.palettes[i].settings.paletteOffset) as u32;
            let faded: crate::global::Loan<'_, u16> =
                crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[offset]));
            let unfaded: crate::global::Loan<'_, u16> =
                crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[offset]));
            crate::c::copy(
                faded.cast::<u8>(),
                unfaded.cast::<u8>(),
                crate::gl!(flash.palettes[i].settings.numColors) as u32 * 2,
            );
            crate::gl!(flash.palettes[i].set_state(0));
            crate::gl!(flash.palettes[i].fadeCycleCounter = 0);
            crate::gl!(flash.palettes[i].delayCounter = 0);
            if crate::gl!(flash.palettes[i].settings.colorDeltaDir()) < 0 {
                crate::gl!(flash.palettes[i].colorDelta = -1);
            } else {
                crate::gl!(flash.palettes[i].colorDelta = 1);
            }
        }
    }
    if flags == 0xFFFF {
        crate::gl!(flash.enabled = 0);
        crate::gl!(flash.flags = 0);
    } else {
        crate::gl!(flash.flags &= !flags);
    }
}
pub fn InitPulseBlend(pulseBlend: &crate::global::Global<PulseBlend>) {
    crate::gl!(pulseBlend.usedPulseBlendPalettes = 0);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&pulseBlend.pulseBlendPalettes)).cast::<u8>(),
        0,
        192,
    );
    for i in 0..16u8 {
        crate::gl!(pulseBlend.pulseBlendPalettes[i].paletteSelector = i);
    }
}
pub fn InitPulseBlendPaletteSettings(
    pulseBlend: &crate::global::Global<PulseBlend>,
    settings: crate::global::Loan<'_, PulseBlendSettings>,
) -> i32 {
    let mut i: u8 = 0;
    let mut pulseBlendPalette: crate::global::Loan<'_, PulseBlendPalette> =
        crate::global::Link::NULL;
    if crate::gl!(pulseBlend.pulseBlendPalettes[0].inUse()) == 0 {
        pulseBlendPalette = crate::global::Loan::to(crate::gl!(&pulseBlend.pulseBlendPalettes[0]));
    } else {
        while ({
            i += 1;
            i
        }) < 16
        {
            if crate::gl!(pulseBlend.pulseBlendPalettes[i].inUse()) == 0 {
                pulseBlendPalette =
                    crate::global::Loan::to(crate::gl!(&pulseBlend.pulseBlendPalettes[i]));
                break;
            }
        }
    }
    if pulseBlendPalette.is_null() {
        return 0xFF;
    }
    (*pulseBlendPalette).set_blendCoeff(0);
    (*pulseBlendPalette).set_fadeDirection(0);
    (*pulseBlendPalette).set_available(1);
    (*pulseBlendPalette).set_inUse(1);
    (*pulseBlendPalette).delayCounter = 0;
    (*pulseBlendPalette).fadeCycleCounter = 0;
    memcpy(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    &raw mut (*pulseBlendPalette).pulseBlendSettings as *mut u8,
                )
            }
        },
        settings.cast(),
        8,
    );
    i as i32
}
fn ClearPulseBlendPalettesSettings(pulseBlendPalette: &crate::global::Global<PulseBlendPalette>) {
    let mut i: u16 = 0;
    if crate::gl!(pulseBlendPalette.available()) == 0
        && crate::gl!(
            pulseBlendPalette
                .pulseBlendSettings
                .restorePaletteOnUnload()
        ) != 0
    {
        i = crate::gl!(pulseBlendPalette.pulseBlendSettings.paletteOffset);
        while (i as i32)
            < crate::gl!(pulseBlendPalette.pulseBlendSettings.paletteOffset) as i32
                + crate::gl!(pulseBlendPalette.pulseBlendSettings.numColors) as i32
        {
            crate::gl!(gPlttBufferFaded[i] = crate::gl!(gPlttBufferUnfaded[i]));
            i += 1;
        }
    }
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&pulseBlendPalette.pulseBlendSettings)).cast::<u8>(),
        0,
        8,
    );
    crate::gl!(pulseBlendPalette.set_blendCoeff(0));
    crate::gl!(pulseBlendPalette.set_fadeDirection(0));
    crate::gl!(pulseBlendPalette.set_unk1_5(0));
    crate::gl!(pulseBlendPalette.set_available(1));
    crate::gl!(pulseBlendPalette.set_inUse(0));
    crate::gl!(pulseBlendPalette.fadeCycleCounter = 0);
    crate::gl!(pulseBlendPalette.delayCounter = 0);
}
pub fn UnloadUsedPulseBlendPalettes(
    pulseBlend: &crate::global::Global<PulseBlend>,
    mut pulseBlendPaletteSelector: u16,
    multiSelection: u8,
) {
    if multiSelection == 0 {
        ClearPulseBlendPalettesSettings(crate::gl!(
            &pulseBlend.pulseBlendPalettes[pulseBlendPaletteSelector as i32 & 0xF]
        ));
    } else {
        for i in 0..16u16 {
            if pulseBlendPaletteSelector as i32 & 1 != 0
                && crate::gl!(pulseBlend.pulseBlendPalettes[i].inUse()) != 0
            {
                ClearPulseBlendPalettesSettings(crate::gl!(&pulseBlend.pulseBlendPalettes[i]));
            }
            pulseBlendPaletteSelector >>= 1;
        }
    }
}
pub fn MarkUsedPulseBlendPalettes(
    pulseBlend: &crate::global::Global<PulseBlend>,
    mut pulseBlendPaletteSelector: u16,
    multiSelection: u8,
) {
    let mut i: u8 = 0;
    if multiSelection == 0 {
        i = pulseBlendPaletteSelector as u8 & 0xF;
        crate::gl!(pulseBlend.pulseBlendPalettes[i].set_available(0));
        crate::gl!(pulseBlend.usedPulseBlendPalettes |= shl_i32(1, i as u32) as u16);
    } else {
        for i in 0..16u8 {
            if pulseBlendPaletteSelector as i32 & 1 == 0
                || crate::gl!(pulseBlend.pulseBlendPalettes[i].inUse()) == 0
                || crate::gl!(pulseBlend.pulseBlendPalettes[i].available()) == 0
            {
                pulseBlendPaletteSelector <<= 1;
            } else {
                crate::gl!(pulseBlend.pulseBlendPalettes[i].set_available(0));
                crate::gl!(pulseBlend.usedPulseBlendPalettes |= shl_i32(1, i as u32) as u16);
            }
        }
    }
}
pub fn UnmarkUsedPulseBlendPalettes(
    pulseBlend: &crate::global::Global<PulseBlend>,
    mut pulseBlendPaletteSelector: u16,
    multiSelection: u8,
) {
    let mut i: u16 = 0;
    let mut pulseBlendPalette: &crate::global::Global<PulseBlendPalette> = crate::global::nothing();
    let j: u8 = 0;
    if multiSelection == 0 {
        pulseBlendPalette =
            crate::gl!(&pulseBlend.pulseBlendPalettes[pulseBlendPaletteSelector as i32 & 0xF]);
        if crate::gl!(pulseBlendPalette.available()) == 0
            && crate::gl!(pulseBlendPalette.inUse()) != 0
        {
            if crate::gl!(
                pulseBlendPalette
                    .pulseBlendSettings
                    .restorePaletteOnUnload()
            ) != 0
            {
                i = crate::gl!(pulseBlendPalette.pulseBlendSettings.paletteOffset);
                while (i as i32)
                    < crate::gl!(pulseBlendPalette.pulseBlendSettings.paletteOffset) as i32
                        + crate::gl!(pulseBlendPalette.pulseBlendSettings.numColors) as i32
                {
                    crate::gl!(gPlttBufferFaded[i] = crate::gl!(gPlttBufferUnfaded[i]));
                    i += 1;
                }
            }
            crate::gl!(pulseBlendPalette.set_available(1));
            crate::gl!(pulseBlend.usedPulseBlendPalettes &= !(shl_i32(1, j as u32) as u16));
        }
    } else {
        for j in 0..16u8 {
            pulseBlendPalette = crate::gl!(&pulseBlend.pulseBlendPalettes[j]);
            if pulseBlendPaletteSelector as i32 & 1 == 0
                || crate::gl!(pulseBlendPalette.available()) != 0
                || crate::gl!(pulseBlendPalette.inUse()) == 0
            {
                pulseBlendPaletteSelector <<= 1;
            } else {
                if crate::gl!(
                    pulseBlendPalette
                        .pulseBlendSettings
                        .restorePaletteOnUnload()
                ) != 0
                {
                    i = crate::gl!(pulseBlendPalette.pulseBlendSettings.paletteOffset);
                    while (i as i32)
                        < crate::gl!(pulseBlendPalette.pulseBlendSettings.paletteOffset) as i32
                            + crate::gl!(pulseBlendPalette.pulseBlendSettings.numColors) as i32
                    {
                        crate::gl!(gPlttBufferFaded[i] = crate::gl!(gPlttBufferUnfaded[i]));
                        i += 1;
                    }
                }
                crate::gl!(pulseBlendPalette.set_available(1));
                crate::gl!(pulseBlend.usedPulseBlendPalettes &= !(shl_i32(1, j as u32) as u16));
            }
        }
    }
}
pub fn UpdatePulseBlend(pulseBlend: &crate::global::Global<PulseBlend>) {
    let mut pulseBlendPalette: &crate::global::Global<PulseBlendPalette> = crate::global::nothing();
    if crate::gl!(pulseBlend.usedPulseBlendPalettes) != 0 {
        for i in 0..16u8 {
            pulseBlendPalette = crate::gl!(&pulseBlend.pulseBlendPalettes[i]);
            if crate::gl!(pulseBlendPalette.available()) == 0
                && crate::gl!(pulseBlendPalette.inUse()) != 0
                && (crate::gl!(gPaletteFade.active()) == 0
                    || crate::gl!(pulseBlendPalette.pulseBlendSettings.unk7_7()) == 0)
                && ({
                    crate::gl!(pulseBlendPalette.delayCounter -= 1);
                    crate::gl!(pulseBlendPalette.delayCounter)
                }) == 0xFF
            {
                crate::gl!(
                    pulseBlendPalette.delayCounter =
                        crate::gl!(pulseBlendPalette.pulseBlendSettings.delay)
                );
                BlendPalette(
                    crate::gl!(pulseBlendPalette.pulseBlendSettings.paletteOffset),
                    crate::gl!(pulseBlendPalette.pulseBlendSettings.numColors) as u16,
                    crate::gl!(pulseBlendPalette.blendCoeff()),
                    crate::gl!(pulseBlendPalette.pulseBlendSettings.blendColor),
                );
                match crate::gl!(pulseBlendPalette.pulseBlendSettings.fadeType()) {
                    0 => {
                        if ({
                            let t2 = crate::gl!(pulseBlendPalette.blendCoeff());
                            crate::gl!(
                                pulseBlendPalette
                                    .set_blendCoeff(crate::gl!(pulseBlendPalette.blendCoeff()) + 1)
                            );
                            t2
                        }) as i32
                            == crate::gl!(pulseBlendPalette.pulseBlendSettings.maxBlendCoeff())
                                as i32
                        {
                            crate::gl!(pulseBlendPalette.fadeCycleCounter += 1);
                            crate::gl!(pulseBlendPalette.set_blendCoeff(0));
                        }
                    }
                    1 => {
                        if crate::gl!(pulseBlendPalette.fadeDirection()) != 0 {
                            if ({
                                crate::gl!(pulseBlendPalette.set_blendCoeff(
                                    crate::gl!(pulseBlendPalette.blendCoeff()) - 1
                                ));
                                crate::gl!(pulseBlendPalette.blendCoeff())
                            }) == 0
                            {
                                crate::gl!(pulseBlendPalette.fadeCycleCounter += 1);
                                crate::gl!(pulseBlendPalette.set_fadeDirection(
                                    crate::gl!(pulseBlendPalette.fadeDirection()) ^ 1
                                ));
                            }
                        } else {
                            let max: u8 =
                                (crate::gl!(pulseBlendPalette.pulseBlendSettings.maxBlendCoeff())
                                    as u8
                                    - 1)
                                    & 0xF;
                            if ({
                                let t4 = crate::gl!(pulseBlendPalette.blendCoeff());
                                crate::gl!(pulseBlendPalette.set_blendCoeff(
                                    crate::gl!(pulseBlendPalette.blendCoeff()) + 1
                                ));
                                t4
                            }) == max
                            {
                                crate::gl!(pulseBlendPalette.fadeCycleCounter += 1);
                                crate::gl!(pulseBlendPalette.set_fadeDirection(
                                    crate::gl!(pulseBlendPalette.fadeDirection()) ^ 1
                                ));
                            }
                        }
                    }
                    -2 => {
                        if crate::gl!(pulseBlendPalette.fadeDirection()) != 0 {
                            crate::gl!(pulseBlendPalette.set_blendCoeff(0));
                        } else {
                            crate::gl!(pulseBlendPalette.set_blendCoeff(
                                crate::gl!(pulseBlendPalette.pulseBlendSettings.maxBlendCoeff())
                                    as u8
                                    & 0xF,
                            ));
                        }
                        crate::gl!(
                            pulseBlendPalette.set_fadeDirection(
                                crate::gl!(pulseBlendPalette.fadeDirection()) ^ 1
                            )
                        );
                        crate::gl!(pulseBlendPalette.fadeCycleCounter += 1);
                    }
                    _ => {}
                }
                if crate::gl!(pulseBlendPalette.pulseBlendSettings.numFadeCycles) != 0xFF
                    && crate::gl!(pulseBlendPalette.fadeCycleCounter)
                        == crate::gl!(pulseBlendPalette.pulseBlendSettings.numFadeCycles)
                {
                    UnmarkUsedPulseBlendPalettes(
                        pulseBlend,
                        crate::gl!(pulseBlendPalette.paletteSelector) as u16,
                        FALSE,
                    );
                }
            }
        }
    }
}
pub fn FillTilemapRect(
    mut dest: crate::global::Loan<'_, u16>,
    value: u16,
    left: u8,
    top: u8,
    width: u8,
    height: u8,
) {
    let mut _dest: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    dest = dest.at(top as i32 * 32 + left as i32);
    for i in 0..height {
        _dest = dest.at(i as i32 * 32);
        for j in 0..width {
            *({
                let t1 = _dest;
                _dest = _dest.at(1);
                t1
            }) = value;
        }
    }
}
pub fn SetTilemapRect(
    mut dest: crate::global::Loan<'_, u16>,
    src: crate::global::Loan<'_, u16>,
    left: u8,
    top: u8,
    width: u8,
    height: u8,
) {
    let mut _dest: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut _src: crate::global::Loan<'_, u16> = src;
    dest = dest.at(top as i32 * 32 + left as i32);
    for i in 0..height {
        _dest = dest.at(i as i32 * 32);
        for j in 0..width {
            *({
                let t1 = _dest;
                _dest = _dest.at(1);
                t1
            }) = *({
                let t3 = _src;
                _src = _src.at(1);
                t3
            });
        }
    }
}
fn FillTilemapRect_Unused(
    dest: crate::global::Loan<'_, u8>,
    value: u16,
    left: u8,
    top: u8,
    width: u8,
    height: u8,
) {
    let mut x: u8 = 0;
    let mut y: u8 = top;
    for i in 0..height {
        x = left;
        for j in 0..width {
            *dest
                .cast::<u8>()
                .at(y as i32 * 64 + x as i32 * 2)
                .cast::<u8>()
                .cast::<u16>() = value;
            x = ((x as i32 + 1) % 32) as u8;
        }
        y = ((y as i32 + 1) % 32) as u8;
    }
}
fn SetTilemapRect_Unused(
    dest: crate::global::Loan<'_, u8>,
    src: crate::global::Loan<'_, u16>,
    left: u8,
    top: u8,
    width: u8,
    height: u8,
) {
    let mut x: u8 = 0;
    let mut _src: crate::global::Loan<'_, u16> = src;
    let mut y: u8 = top;
    for i in 0..height {
        x = left;
        for j in 0..width {
            *dest
                .cast::<u8>()
                .at(y as i32 * 64 + x as i32 * 2)
                .cast::<u8>()
                .cast::<u16>() = *({
                let t2 = _src;
                _src = _src.at(1);
                t2
            });
            x = ((x as i32 + 1) % 32) as u8;
        }
        y = ((y as i32 + 1) % 32) as u8;
    }
}
