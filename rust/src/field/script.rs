//! The script engine: bytecode contexts, the global script context that
//! yields to the game loop on wait commands, map header scripts, and the
//! "RAM script" that Mystery Gift can install into the save.

use crate::event_data::VarGet;
use crate::load_save::gSaveBlock1Ptr;
use crate::mystery_gift::ValidateSavedWonderCard;
use crate::util::CalcCRC16WithTable;

const RAM_SCRIPT_MAGIC: u8 = 51;

const SCRIPT_MODE_STOPPED: u8 = 0;
const SCRIPT_MODE_BYTECODE: u8 = 1;
const SCRIPT_MODE_NATIVE: u8 = 2;

const CONTEXT_RUNNING: u8 = 0;
const CONTEXT_WAITING: u8 = 1;
const CONTEXT_SHUTDOWN: u8 = 2;

const MAP_SCRIPT_ON_LOAD: u8 = 1;
const MAP_SCRIPT_ON_FRAME_TABLE: u8 = 2;
const MAP_SCRIPT_ON_TRANSITION: u8 = 3;
const MAP_SCRIPT_ON_WARP_INTO_MAP_TABLE: u8 = 4;
const MAP_SCRIPT_ON_RESUME: u8 = 5;
const MAP_SCRIPT_ON_DIVE_WARP: u8 = 6;
const MAP_SCRIPT_ON_RETURN_TO_FIELD: u8 = 7;
const MAP_UNDEFINED_GROUP: u8 = 0xff;
const MAP_UNDEFINED_NUM: u8 = 0xff;
/// `LOCALID_PLAYER`, used here to mean "no object".
const NO_OBJECT: u8 = 0xff;

/// `struct ScriptContext`, 0x74 bytes.
const CTX_SIZE: usize = 0x74;
const CTX_STACK_DEPTH: usize = 0x00;
const CTX_MODE: usize = 0x01;
const CTX_NATIVE_PTR: usize = 0x04;
const CTX_SCRIPT_PTR: usize = 0x08;
const CTX_STACK: usize = 0x0c;
const STACK_SIZE: usize = 20;
const CTX_CMD_TABLE: usize = 0x5c;
const CTX_CMD_TABLE_END: usize = 0x60;
const CTX_DATA: usize = 0x64;

/// `gSaveBlock1Ptr->ramScript`: checksum, then `struct RamScriptData`.
const SB1_RAM_SCRIPT: usize = 0x3728;
const RAM_SCRIPT_SIZE: usize = 0x3ec;
const RAM_SCRIPT_DATA: usize = 4;
const RAM_SCRIPT_DATA_SIZE: u32 = 0x3e8;
const DATA_MAGIC: usize = 0;
const DATA_MAP_GROUP: usize = 1;
const DATA_MAP_NUM: usize = 2;
const DATA_LOCAL_ID: usize = 3;
const DATA_SCRIPT: usize = 4;
const RAM_SCRIPT_CAPACITY: u16 = 0x3e3;
const SB1_LOCATION_MAP_GROUP: usize = 4;
const SB1_LOCATION_MAP_NUM: usize = 5;
const MAP_HEADER_MAP_SCRIPTS: usize = 8;

type ScrCmdFunc = fn(crate::global::Link<u8>) -> u8;

static GLOBAL_STATUS: crate::global::Global<u8> = crate::global::Global::new(0);
static GLOBAL_CONTEXT: crate::global::Global<crate::ffi::Align4<[u8; CTX_SIZE]>> =
    crate::global::Global::new(crate::ffi::Align4([0; CTX_SIZE]));
static IMMEDIATE_CONTEXT: crate::global::Global<crate::ffi::Align4<[u8; CTX_SIZE]>> =
    crate::global::Global::new(crate::ffi::Align4([0; CTX_SIZE]));
static LOCK_FIELD_CONTROLS: crate::global::Global<u8> = crate::global::Global::new(0);

#[inline]
fn global_context() -> crate::global::Link<u8> {
    // SAFETY: a global.
    crate::global::Loan::to(crate::gl!(&GLOBAL_CONTEXT)).cast()
}

#[inline]
fn immediate_context() -> crate::global::Link<u8> {
    // SAFETY: a global.
    crate::global::Loan::to(crate::gl!(&IMMEDIATE_CONTEXT)).cast()
}

#[inline]
fn script_ptr(ctx: crate::global::Link<u8>) -> crate::global::Link<crate::global::Rom<u8>> {
    ctx.add(CTX_SCRIPT_PTR).cast()
}

#[inline]
fn set_global_status(status: u8) {
    {
        GLOBAL_STATUS.set(status)
    };
}

#[unsafe(no_mangle)]
pub fn InitScriptContext(
    ctx: crate::global::Link<u8>,
    cmd_table: crate::global::Rom<u8>,
    cmd_table_end: crate::global::Rom<u8>,
) {
    {
        *ctx.at(CTX_MODE) = SCRIPT_MODE_STOPPED;
        script_ptr(ctx).write(crate::global::Rom::NULL);
        *ctx.at(CTX_STACK_DEPTH) = 0;
        ctx.add(CTX_NATIVE_PTR)
            .cast::<crate::global::Rom<u8>>()
            .write(crate::global::Rom::NULL);
        ctx.add(CTX_CMD_TABLE)
            .cast::<crate::global::Rom<u8>>()
            .write(cmd_table);
        ctx.add(CTX_CMD_TABLE_END)
            .cast::<crate::global::Rom<u8>>()
            .write(cmd_table_end);
        ctx.add(CTX_DATA).write_bytes(0, 16);
        ctx.add(CTX_STACK).write_bytes(0, STACK_SIZE * 4);
    }
}

#[unsafe(no_mangle)]
pub fn SetupBytecodeScript(ctx: crate::global::Link<u8>, ptr: crate::global::Rom<u8>) -> u8 {
    {
        script_ptr(ctx).write(ptr)
    };
    {
        *ctx.at(CTX_MODE) = SCRIPT_MODE_BYTECODE
    };
    1
}

#[unsafe(no_mangle)]
pub fn SetupNativeScript(ctx: crate::global::Loan<'_, u8>, ptr: Option<fn() -> u8>) {
    {
        *ctx.at(CTX_MODE) = SCRIPT_MODE_NATIVE
    };
    ctx.add(CTX_NATIVE_PTR)
        .cast::<Option<fn() -> u8>>()
        .write(ptr);
}

#[unsafe(no_mangle)]
pub fn StopScript(ctx: crate::global::Link<u8>) {
    {
        *ctx.at(CTX_MODE) = SCRIPT_MODE_STOPPED
    };
    {
        script_ptr(ctx).write(crate::global::Rom::NULL)
    };
}

/// Runs commands until one asks to yield. Returns FALSE once the script has
/// stopped.
#[unsafe(no_mangle)]
pub fn RunScriptCommand(ctx: crate::global::Link<u8>) -> u8 {
    match { *ctx.at(CTX_MODE) } {
        SCRIPT_MODE_STOPPED => return 0,
        SCRIPT_MODE_NATIVE => {
            // Call the native function; continue with bytecode once it (or
            // the missing function) says so.
            let native = { ctx.add(CTX_NATIVE_PTR).cast::<Option<fn() -> u8>>().read() };
            if let Some(native) = native {
                if { native() } == 1 {
                    {
                        *ctx.at(CTX_MODE) = SCRIPT_MODE_BYTECODE
                    };
                }
                return 1;
            }
            {
                *ctx.at(CTX_MODE) = SCRIPT_MODE_BYTECODE
            };
        }
        SCRIPT_MODE_BYTECODE => {}
        _ => return 1,
    }

    loop {
        let ptr = { script_ptr(ctx).read() };
        if ptr.is_null() {
            {
                *ctx.at(CTX_MODE) = SCRIPT_MODE_STOPPED
            };
            return 0;
        }
        if ptr.as_ptr() as usize
            == crate::global::Rom::<u32>::table(&crate::data::scrcmd::gNullScriptPtr).get() as usize
        {
            loop {
                halt();
            }
        }
        let cmd_code = { ptr.read() };
        {
            script_ptr(ctx).write(ptr.wrapping_add(1))
        };
        let table = {
            ctx.add(CTX_CMD_TABLE)
                .cast::<crate::global::Rom<ScrCmdFunc>>()
                .read()
        };
        let end = {
            ctx.add(CTX_CMD_TABLE_END)
                .cast::<crate::global::Rom<ScrCmdFunc>>()
                .read()
        };
        let func = table.wrapping_add(usize::from(cmd_code));
        if func >= end {
            {
                *ctx.at(CTX_MODE) = SCRIPT_MODE_STOPPED
            };
            return 0;
        }
        if { (func.read())(ctx) } == 1 {
            return 1;
        }
    }
}

/// `svc 2`: the BIOS Halt.
#[inline]
fn halt() {
    #[cfg(target_arch = "arm")]
    unsafe {
        core::arch::asm!("svc 2")
    };
}

fn script_push(ctx: crate::global::Link<u8>, ptr: crate::global::Rom<u8>) -> bool {
    let depth = usize::from(*ctx.at(CTX_STACK_DEPTH));
    if depth + 1 >= STACK_SIZE {
        return true;
    }
    ctx.add(CTX_STACK + depth * 4)
        .cast::<crate::global::Rom<u8>>()
        .write(ptr);
    {
        *ctx.at(CTX_STACK_DEPTH) = depth as u8 + 1
    };
    false
}

fn script_pop(ctx: crate::global::Loan<'_, u8>) -> crate::global::Rom<u8> {
    let depth = { *ctx.at(CTX_STACK_DEPTH) };
    if depth == 0 {
        return crate::global::Rom::NULL;
    }
    {
        *ctx.at(CTX_STACK_DEPTH) = depth - 1
    };
    ctx.add(CTX_STACK + usize::from(depth - 1) * 4)
        .cast::<crate::global::Rom<u8>>()
        .read()
}

#[unsafe(no_mangle)]
pub fn ScriptJump(ctx: crate::global::Link<u8>, ptr: crate::global::Rom<u8>) {
    {
        script_ptr(ctx).write(ptr)
    };
}

#[unsafe(no_mangle)]
pub fn ScriptCall(ctx: crate::global::Link<u8>, ptr: crate::global::Rom<u8>) {
    {
        script_push(ctx, script_ptr(ctx).read())
    };
    {
        script_ptr(ctx).write(ptr)
    };
}

#[unsafe(no_mangle)]
pub fn ScriptReturn(ctx: crate::global::Link<u8>) {
    let ptr = { script_pop(ctx) };
    {
        script_ptr(ctx).write(ptr)
    };
}

#[inline]
fn read_byte(ctx: crate::global::Link<u8>) -> u8 {
    let ptr = { script_ptr(ctx).read() };
    {
        script_ptr(ctx).write(ptr.wrapping_add(1))
    };
    ptr.read()
}

#[unsafe(no_mangle)]
pub fn ScriptReadHalfword(ctx: crate::global::Link<u8>) -> u16 {
    let low = u16::from(read_byte(ctx));
    let high = u16::from(read_byte(ctx));
    low | (high << 8)
}

#[unsafe(no_mangle)]
pub fn ScriptReadWord(ctx: crate::global::Link<u8>) -> u32 {
    let bytes = {
        [
            read_byte(ctx),
            read_byte(ctx),
            read_byte(ctx),
            read_byte(ctx),
        ]
    };
    u32::from_le_bytes(bytes)
}

#[unsafe(no_mangle)]
pub fn LockPlayerFieldControls() {
    {
        crate::global::Loan::to(&LOCK_FIELD_CONTROLS).write(1)
    };
}

#[unsafe(no_mangle)]
pub fn UnlockPlayerFieldControls() {
    {
        crate::global::Loan::to(&LOCK_FIELD_CONTROLS).write(0)
    };
}

#[unsafe(no_mangle)]
pub fn ArePlayerFieldControlsLocked() -> u8 {
    LOCK_FIELD_CONTROLS.get()
}

#[unsafe(no_mangle)]
pub fn ScriptContext_IsEnabled() -> u8 {
    u8::from({ GLOBAL_STATUS.get() } == CONTEXT_RUNNING)
}

#[unsafe(no_mangle)]
pub fn ScriptContext_Init() {
    {
        InitScriptContext(
            global_context(),
            crate::label!(gScriptCmdTable),
            crate::label!(gScriptCmdTableEnd),
        )
    };
    set_global_status(CONTEXT_SHUTDOWN);
}

/// Runs the global script until it waits. Returns TRUE if there is more to
/// run, FALSE when it finished or is waiting/shut down.
#[unsafe(no_mangle)]
pub fn ScriptContext_RunScript() -> u8 {
    let status = { GLOBAL_STATUS.get() };
    if status == CONTEXT_SHUTDOWN || status == CONTEXT_WAITING {
        return 0;
    }
    {
        LockPlayerFieldControls()
    };
    if { RunScriptCommand(global_context()) } == 0 {
        set_global_status(CONTEXT_SHUTDOWN);
        {
            UnlockPlayerFieldControls()
        };
        return 0;
    }
    1
}

#[unsafe(no_mangle)]
pub fn ScriptContext_SetupScript(ptr: crate::global::Rom<u8>) {
    {
        InitScriptContext(
            global_context(),
            crate::label!(gScriptCmdTable),
            crate::label!(gScriptCmdTableEnd),
        )
    };
    {
        SetupBytecodeScript(global_context(), ptr)
    };
    {
        LockPlayerFieldControls()
    };
    set_global_status(CONTEXT_RUNNING);
}

#[unsafe(no_mangle)]
pub fn ScriptContext_Stop() {
    set_global_status(CONTEXT_WAITING);
}

#[unsafe(no_mangle)]
pub fn ScriptContext_Enable() {
    set_global_status(CONTEXT_RUNNING);
    {
        LockPlayerFieldControls()
    };
}

/// Runs a script to completion in its own context (map header scripts).
#[unsafe(no_mangle)]
pub fn RunScriptImmediately(ptr: crate::global::Rom<u8>) {
    let ctx = immediate_context();
    {
        InitScriptContext(
            ctx,
            crate::label!(gScriptCmdTable),
            crate::label!(gScriptCmdTableEnd),
        )
    };
    {
        SetupBytecodeScript(ctx, ptr)
    };
    while { RunScriptCommand(ctx) } == 1 {}
}

/// `T2_READ_PTR`: an unaligned little-endian pointer.
#[inline]
fn read_unaligned_ptr(ptr: crate::global::View<'_, u8>) -> crate::global::Link<u8> {
    {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(ptr.cast::<u32>().as_ptr().read_unaligned() as usize as *mut u8)
        }
    }
}

#[unsafe(no_mangle)]
pub fn MapHeaderGetScriptTable(tag: u8) -> crate::global::Link<u8> {
    let mut scripts = {
        crate::global::Loan::to(crate::gl!(&@at crate::fieldmap::gMapHeader;))
            .cast::<u8>()
            .add(MAP_HEADER_MAP_SCRIPTS)
            .cast::<crate::global::Rom<u8>>()
            .read()
    };
    if scripts.is_null() {
        return crate::global::Link::NULL;
    }
    loop {
        let entry = { scripts.read() };
        if entry == 0 {
            return crate::global::Link::NULL;
        }
        if entry == tag {
            return read_unaligned_ptr(scripts.add(1));
        }
        scripts = scripts.wrapping_add(5);
    }
}

#[unsafe(no_mangle)]
pub fn MapHeaderRunScriptType(tag: u8) {
    let ptr = { MapHeaderGetScriptTable(tag) };
    if !ptr.is_null() {
        {
            RunScriptImmediately(ptr.rom())
        };
    }
}

/// Finds the first entry of a frame/warp table whose two vars are equal.
#[unsafe(no_mangle)]
pub fn MapHeaderCheckScriptTable(tag: u8) -> crate::global::Link<u8> {
    let mut ptr = { MapHeaderGetScriptTable(tag) }.ptr().cast_const();
    if ptr.is_null() {
        return crate::global::Link::NULL;
    }
    loop {
        let var1 = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                ptr.cast::<u16>().read_unaligned()
            }
        };
        if var1 == 0 {
            return crate::global::Link::NULL;
        }
        let var2 = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                ptr.add(2).cast::<u16>().read_unaligned()
            }
        };
        if { VarGet(var1) } == { VarGet(var2) } {
            return {
                read_unaligned_ptr(unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(ptr.add(4))
                })
            };
        }
        ptr = ptr.wrapping_add(8);
    }
}

#[unsafe(no_mangle)]
pub fn RunOnLoadMapScript() {
    {
        MapHeaderRunScriptType(MAP_SCRIPT_ON_LOAD)
    };
}

#[unsafe(no_mangle)]
pub fn RunOnTransitionMapScript() {
    {
        MapHeaderRunScriptType(MAP_SCRIPT_ON_TRANSITION)
    };
}

#[unsafe(no_mangle)]
pub fn RunOnResumeMapScript() {
    {
        MapHeaderRunScriptType(MAP_SCRIPT_ON_RESUME)
    };
}

#[unsafe(no_mangle)]
pub fn RunOnReturnToFieldMapScript() {
    {
        MapHeaderRunScriptType(MAP_SCRIPT_ON_RETURN_TO_FIELD)
    };
}

#[unsafe(no_mangle)]
pub fn RunOnDiveWarpMapScript() {
    {
        MapHeaderRunScriptType(MAP_SCRIPT_ON_DIVE_WARP)
    };
}

#[unsafe(no_mangle)]
pub fn TryRunOnFrameMapScript() -> u8 {
    let ptr = { MapHeaderCheckScriptTable(MAP_SCRIPT_ON_FRAME_TABLE) };
    if ptr.is_null() {
        return 0;
    }
    {
        ScriptContext_SetupScript(ptr.rom())
    };
    1
}

#[unsafe(no_mangle)]
pub fn TryRunOnWarpIntoMapScript() {
    let ptr = { MapHeaderCheckScriptTable(MAP_SCRIPT_ON_WARP_INTO_MAP_TABLE) };
    if !ptr.is_null() {
        {
            RunScriptImmediately(ptr.rom())
        };
    }
}

#[inline]
fn ram_script() -> crate::global::Link<u8> {
    {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                (gSaveBlock1Ptr.as_ptr().cast_const())
                    .read()
                    .cast::<u8>()
                    .add(SB1_RAM_SCRIPT),
            )
        }
    }
}

#[inline]
fn ram_script_data() -> crate::global::Link<u8> {
    ram_script().add(RAM_SCRIPT_DATA)
}

#[inline]
fn stored_checksum() -> u32 {
    ram_script().cast::<u32>().read()
}

#[unsafe(no_mangle)]
pub fn CalculateRamScriptChecksum() -> u32 {
    u32::from(CalcCRC16WithTable(
        ram_script_data().rom(),
        RAM_SCRIPT_DATA_SIZE,
    ))
}

#[unsafe(no_mangle)]
pub fn ClearRamScript() {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            ram_script().ptr().write_bytes(0, RAM_SCRIPT_SIZE)
        }
    };
}

#[unsafe(no_mangle)]
pub fn InitRamScript(
    script: crate::global::View<'_, u8>,
    script_size: u16,
    map_group: u8,
    map_num: u8,
    local_id: u8,
) -> u8 {
    {
        ClearRamScript()
    };
    if script_size > RAM_SCRIPT_CAPACITY {
        return 0;
    }
    let data = { ram_script_data() };
    {
        data.add(DATA_MAGIC).write(RAM_SCRIPT_MAGIC);
        data.add(DATA_MAP_GROUP).write(map_group);
        data.add(DATA_MAP_NUM).write(map_num);
        data.add(DATA_LOCAL_ID).write(local_id);
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(
                script.as_ptr(),
                data.add(DATA_SCRIPT).ptr(),
                usize::from(script_size),
            )
        };
        ram_script()
            .cast::<u32>()
            .write(CalculateRamScriptChecksum());
    }
    1
}

/// Replaces an object's script with the installed RAM script, if one is
/// installed for this map and object and its checksum holds.
#[unsafe(no_mangle)]
pub fn GetRamScript(local_id: u8, script: crate::global::Rom<u8>) -> crate::global::Rom<u8> {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw mut (*(crate::gl!(&raw @at crate::scrcmd::gRamScriptRetAddr;).cast_const())
                .cast::<*const u8>()
                .cast_mut()))
                .write(core::ptr::null())
        }
    };
    let data = { ram_script_data() };
    let sb1 = { gSaveBlock1Ptr.link().cast::<u8>() };
    let matches = {
        (unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            data.ptr().add(DATA_MAGIC).read()
        }) == RAM_SCRIPT_MAGIC
            && unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                data.ptr().add(DATA_MAP_GROUP).read()
            } == {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                sb1.add(SB1_LOCATION_MAP_GROUP).read()
            }
            && unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                data.ptr().add(DATA_MAP_NUM).read()
            } == {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                sb1.add(SB1_LOCATION_MAP_NUM).read()
            }
            && unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                data.ptr().add(DATA_LOCAL_ID).read()
            } == local_id
    };
    if !matches {
        return script;
    }
    if { CalculateRamScriptChecksum() } != { stored_checksum() } {
        {
            ClearRamScript()
        };
        return script;
    }
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw mut (*(crate::gl!(&raw @at crate::scrcmd::gRamScriptRetAddr;).cast_const())
                .cast::<*const u8>()
                .cast_mut()))
                .write(script.as_ptr())
        }
    };
    data.add(DATA_SCRIPT).rom()
}

fn is_unbound_ram_script(data: crate::global::View<'_, u8>) -> bool {
    {
        data.at(DATA_MAGIC).get() == RAM_SCRIPT_MAGIC
            && data.at(DATA_MAP_GROUP).get() == MAP_UNDEFINED_GROUP
            && data.at(DATA_MAP_NUM).get() == MAP_UNDEFINED_NUM
            && data.at(DATA_LOCAL_ID).get() == NO_OBJECT
    }
}

#[unsafe(no_mangle)]
pub fn ValidateSavedRamScript() -> u32 {
    let data = { ram_script_data() };
    let valid = { is_unbound_ram_script(data.rom()) } && { CalculateRamScriptChecksum() } == {
        stored_checksum()
    };
    u32::from(valid)
}

#[unsafe(no_mangle)]
pub fn GetSavedRamScriptIfValid() -> crate::global::Link<u8> {
    let data = { ram_script_data() };
    if { ValidateSavedWonderCard() } == 0 || !{ is_unbound_ram_script(data.rom()) } {
        return crate::global::Link::NULL;
    }
    if { CalculateRamScriptChecksum() } != { stored_checksum() } {
        {
            ClearRamScript()
        };
        return crate::global::Link::NULL;
    }
    data.add(DATA_SCRIPT)
}

#[unsafe(no_mangle)]
pub fn InitRamScript_NoObjectEvent(script: crate::global::View<'_, u8>, script_size: u16) {
    let size = script_size.min(RAM_SCRIPT_CAPACITY);
    {
        InitRamScript(
            script,
            size,
            MAP_UNDEFINED_GROUP,
            MAP_UNDEFINED_NUM,
            NO_OBJECT,
        )
    };
}
