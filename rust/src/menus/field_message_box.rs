use crate::ffi::{StringExpandPlaceholders, gStringVar4};
use crate::match_call::IsMatchCallTaskActive;
use crate::menu::AddTextPrinterForMessage;
use crate::menu::ClearDialogWindowAndFrame;
use crate::menu::DrawDialogueFrame;
use crate::menu::LoadMessageBoxAndBorderGfx;
use crate::menu::RunTextPrintersAndIsPrinter0Active;
use crate::task::CreateTask;
use crate::task::DestroyTask;
use crate::task::FindTaskIdByFunc;
use crate::task::task_data_ptr;
use crate::text::gTextFlags;

const FIELD_MESSAGE_BOX_HIDDEN: u8 = 0;
const FIELD_MESSAGE_BOX_NORMAL: u8 = 2;
const FIELD_MESSAGE_BOX_AUTO_SCROLL: u8 = 3;
const TASK_NONE: u8 = 0xff;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static FIELD_MESSAGE_BOX_MODE: crate::global::Global<u8> =
    crate::global::Global::new(FIELD_MESSAGE_BOX_HIDDEN);

/// `StartMatchCallFromScript` with this module's view of its types.
#[inline]
fn StartMatchCallFromScript(a0: crate::global::View<'_, u8>) {
    {
        crate::match_call::StartMatchCallFromScript(a0.link().cast());
    }
}

fn task_state(task_id: u8) -> crate::global::Link<i16> {
    task_data_ptr(task_id, 0)
}

fn task_draw_field_message(task_id: u8) {
    let state = task_state(task_id);
    match { state.read() } {
        0 => {
            {
                LoadMessageBoxAndBorderGfx()
            };
            {
                state.write(1)
            };
        }
        1 => {
            {
                DrawDialogueFrame(0, 1)
            };
            {
                state.write(2)
            };
        }
        2 => {
            if { RunTextPrintersAndIsPrinter0Active() } != 1 {
                {
                    FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_HIDDEN)
                };
                {
                    DestroyTask(task_id)
                };
            }
        }
        _ => {}
    }
}

fn create_draw_task() {
    let _ = { CreateTask(task_draw_field_message, 0x50) };
}

fn destroy_draw_task() {
    let task_id = { FindTaskIdByFunc(task_draw_field_message) };
    if task_id != TASK_NONE {
        {
            DestroyTask(task_id)
        };
    }
}

fn expand_and_start(message: crate::global::View<'_, u8>, allow_skipping: bool) {
    let _ = {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4)).cast(),
            message,
        )
    };
    {
        AddTextPrinterForMessage(allow_skipping as u8)
    };
    {
        create_draw_task()
    };
}

fn start_from_buffer() {
    {
        AddTextPrinterForMessage(1)
    };
    {
        create_draw_task()
    };
}

#[unsafe(no_mangle)]
pub fn InitFieldMessageBox() {
    {
        FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_HIDDEN)
    };
    let flags = crate::global::Loan::to(&gTextFlags).cast::<u8>().read();
    crate::global::Loan::to(&gTextFlags)
        .cast::<u8>()
        .write(flags & !0x0f);
}

#[unsafe(no_mangle)]
pub fn ShowFieldMessage(message: crate::global::View<'_, u8>) -> u8 {
    if { crate::gl!(FIELD_MESSAGE_BOX_MODE) } != FIELD_MESSAGE_BOX_HIDDEN {
        return 0;
    }
    {
        expand_and_start(message, true)
    };
    {
        FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_NORMAL)
    };
    1
}

fn task_hide_pokenav_message_when_done(task_id: u8) {
    if { IsMatchCallTaskActive() } == 0 {
        {
            FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_HIDDEN)
        };
        {
            DestroyTask(task_id)
        };
    }
}

#[unsafe(no_mangle)]
pub fn ShowPokenavFieldMessage(message: crate::global::View<'_, u8>) -> u8 {
    if { crate::gl!(FIELD_MESSAGE_BOX_MODE) } != FIELD_MESSAGE_BOX_HIDDEN {
        return 0;
    }
    let _ = {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4)).cast(),
            message,
        )
    };
    let _ = { CreateTask(task_hide_pokenav_message_when_done, 0) };
    {
        StartMatchCallFromScript(message)
    };
    {
        FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_NORMAL)
    };
    1
}

#[unsafe(no_mangle)]
pub fn ShowFieldAutoScrollMessage(message: crate::global::View<'_, u8>) -> u8 {
    if { crate::gl!(FIELD_MESSAGE_BOX_MODE) } != FIELD_MESSAGE_BOX_HIDDEN {
        return 0;
    }
    {
        FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_AUTO_SCROLL)
    };
    {
        expand_and_start(message, false)
    };
    1
}

#[unsafe(no_mangle)]
pub fn ShowFieldMessageFromBuffer() -> u8 {
    if { crate::gl!(FIELD_MESSAGE_BOX_MODE) } != FIELD_MESSAGE_BOX_HIDDEN {
        return 0;
    }
    {
        FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_NORMAL)
    };
    {
        start_from_buffer()
    };
    1
}

#[unsafe(no_mangle)]
pub fn HideFieldMessageBox() {
    {
        destroy_draw_task()
    };
    {
        ClearDialogWindowAndFrame(0, 1)
    };
    {
        FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_HIDDEN)
    };
}

#[unsafe(no_mangle)]
pub fn GetFieldMessageBoxMode() -> u8 {
    crate::gl!(FIELD_MESSAGE_BOX_MODE)
}

#[unsafe(no_mangle)]
pub fn IsFieldMessageBoxHidden() -> u8 {
    ({ crate::gl!(FIELD_MESSAGE_BOX_MODE) } == FIELD_MESSAGE_BOX_HIDDEN) as u8
}

#[unsafe(no_mangle)]
pub fn StopFieldMessage() {
    {
        destroy_draw_task()
    };
    {
        FIELD_MESSAGE_BOX_MODE.set(FIELD_MESSAGE_BOX_HIDDEN)
    };
}
