"""A small libretro frontend: runs a ROM on mGBA without a window.

The core is found through MGBA_CORE. On Debian and Ubuntu the package
`libretro-mgba` installs it.
"""

import ctypes as C
import hashlib
import os
import sys
import tempfile

BUTTONS = {"B": 0, "SELECT": 2, "START": 3, "UP": 4, "DOWN": 5, "LEFT": 6, "RIGHT": 7, "A": 8, "L": 10, "R": 11}

SET_PIXEL_FORMAT = 10
GET_CAN_DUPE = 3
GET_SYSTEM_DIRECTORY = 9
GET_SAVE_DIRECTORY = 31
SET_MEMORY_MAPS = 36

CORE_PATHS = [
    "/usr/lib/x86_64-linux-gnu/libretro/mgba_libretro.so",
    "/usr/lib/libretro/mgba_libretro.so",
]


class MemoryDescriptor(C.Structure):
    _fields_ = [
        ("flags", C.c_uint64),
        ("ptr", C.c_void_p),
        ("offset", C.c_size_t),
        ("start", C.c_size_t),
        ("select", C.c_size_t),
        ("disconnect", C.c_size_t),
        ("len", C.c_size_t),
        ("addrspace", C.c_char_p),
    ]


class MemoryMap(C.Structure):
    _fields_ = [("descriptors", C.POINTER(MemoryDescriptor)), ("num_descriptors", C.c_uint)]


class GameInfo(C.Structure):
    _fields_ = [("path", C.c_char_p), ("data", C.c_void_p), ("size", C.c_size_t), ("meta", C.c_char_p)]


def find_core():
    for path in [os.environ.get("MGBA_CORE"), *CORE_PATHS]:
        if path and os.path.exists(path):
            return path
    sys.exit("mGBA's libretro core was not found; set MGBA_CORE to its path")


class Gba:
    def __init__(self, rom, save=None):
        self.held = set()
        self.memory = []
        self.frame = None
        self.pixel_format = 0
        self.temp = tempfile.TemporaryDirectory()
        self.temp_name = C.c_char_p(self.temp.name.encode())

        core = self.core = C.CDLL(find_core())
        core.retro_get_memory_data.restype = C.c_void_p
        core.retro_get_memory_size.restype = C.c_size_t
        core.retro_serialize_size.restype = C.c_size_t
        core.retro_serialize.argtypes = core.retro_unserialize.argtypes = [C.c_void_p, C.c_size_t]

        # The core keeps these, so they have to stay alive as long as it does.
        self.callbacks = [
            C.CFUNCTYPE(C.c_bool, C.c_uint, C.c_void_p)(self.on_environment),
            C.CFUNCTYPE(None, C.c_void_p, C.c_uint, C.c_uint, C.c_size_t)(self.on_video),
            C.CFUNCTYPE(None, C.c_int16, C.c_int16)(lambda left, right: None),
            C.CFUNCTYPE(C.c_size_t, C.c_void_p, C.c_size_t)(lambda data, frames: frames),
            C.CFUNCTYPE(None)(lambda: None),
            C.CFUNCTYPE(C.c_int16, C.c_uint, C.c_uint, C.c_uint, C.c_uint)(self.on_input),
        ]
        core.retro_set_environment(self.callbacks[0])
        core.retro_init()
        core.retro_set_video_refresh(self.callbacks[1])
        core.retro_set_audio_sample(self.callbacks[2])
        core.retro_set_audio_sample_batch(self.callbacks[3])
        core.retro_set_input_poll(self.callbacks[4])
        core.retro_set_input_state(self.callbacks[5])

        with open(rom, "rb") as f:
            data = f.read()
        self.rom = C.create_string_buffer(data, len(data))
        info = GameInfo(os.path.abspath(rom).encode(), C.cast(self.rom, C.c_void_p), len(data), None)
        if not core.retro_load_game(C.byref(info)):
            sys.exit(f"mGBA refused {rom}")
        if save:
            C.memmove(core.retro_get_memory_data(0), save, len(save))

    def on_environment(self, command, data):
        command &= 0xFFFF
        if command == SET_PIXEL_FORMAT:
            self.pixel_format = C.cast(data, C.POINTER(C.c_int))[0]
        elif command == SET_MEMORY_MAPS:
            memory_map = C.cast(data, C.POINTER(MemoryMap))[0]
            for i in range(memory_map.num_descriptors):
                d = memory_map.descriptors[i]
                if d.ptr and d.len:
                    self.memory.append((d.start, d.len, d.ptr + d.offset))
        elif command == GET_CAN_DUPE:
            C.cast(data, C.POINTER(C.c_bool))[0] = True
        elif command in (GET_SYSTEM_DIRECTORY, GET_SAVE_DIRECTORY):
            C.cast(data, C.POINTER(C.c_char_p))[0] = self.temp_name.value
        else:
            return False
        return True

    def on_video(self, data, width, height, pitch):
        if data:
            self.frame = (C.string_at(data, pitch * height), width, height, pitch)

    def on_input(self, port, device, index, button):
        return int(port == 0 and device == 1 and button in self.held)

    def run(self, frames):
        for _ in range(frames):
            self.core.retro_run()

    def press(self, button, hold=4, wait=12):
        self.held.add(BUTTONS[button])
        self.run(hold)
        self.held.clear()
        self.run(wait)

    def locate(self, address, size):
        for start, length, ptr in self.memory:
            if start <= address and address + size <= start + length:
                return ptr + address - start
        raise ValueError(f"{address:#x} is not mapped")

    def read(self, address, size):
        return C.string_at(self.locate(address, size), size)

    def write(self, address, data):
        C.memmove(self.locate(address, len(data)), data, len(data))

    def save_memory(self):
        return C.string_at(self.core.retro_get_memory_data(0), self.core.retro_get_memory_size(0))

    def save_state(self):
        size = self.core.retro_serialize_size()
        state = C.create_string_buffer(size)
        assert self.core.retro_serialize(state, size)
        return state.raw

    def load_state(self, state):
        assert self.core.retro_unserialize(C.create_string_buffer(state, len(state)), len(state))

    def screen_hash(self):
        return hashlib.md5(self.frame[0]).digest()

    def colors(self):
        """How many different pixel values are on the screen."""
        data, width, height, pitch = self.frame
        size = 4 if self.pixel_format == 1 else 2
        rows = (data[y * pitch : y * pitch + width * size] for y in range(height))
        return len({row[x : x + size] for row in rows for x in range(0, len(row), size)})

    def screenshot(self, path):
        from PIL import Image

        data, width, height, pitch = self.frame
        mode = {0: "BGR;15", 1: "BGRX", 2: "BGR;16"}[self.pixel_format]
        Image.frombuffer("RGB", (width, height), data, "raw", mode, pitch, 1).save(path)
