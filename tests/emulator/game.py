"""Drives the game: finds its variables in the ELF, runs script commands, starts battles."""

import bisect
import json
import os
import re
import struct
import subprocess

from gba import Gba

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))

# Script commands (data/script_cmd_table.inc)
END = b"\x02"
SETVAR, WAITSTATE, SETFLAG, WARPSILENT, ADDITEM = 0x16, 0x27, 0x29, 0x3B, 0x44
GIVEMON, ADDCOINS, SETWILDBATTLE, DOWILDBATTLE = 0x79, 0xB5, 0xB6, 0xB7

# The game copies nothing here outside of link play, so scripts can be put at the end of EWRAM.
SCRIPT_BUFFER = 0x0203F000


def source(path):
    with open(os.path.join(ROOT, path)) as f:
        return re.sub(r"//.*|/\*.*?\*/", "", f.read())


def constant(path, name):
    return int(re.search(rf"define\s+{name}\s+(0x[0-9a-fA-F]+|\d+)", source(path)).group(1), 0)


def species(name):
    return constant("include/constants/species.h", "SPECIES_" + name)


def item_numbers():
    text = source("include/constants/items.h")
    text = text[text.index("ITEM_NONE") :]
    numbers, number = {}, 0
    for entry in text[: text.index("}")].split(","):
        name, _, value = (part.strip() for part in entry.partition("="))
        if not name:
            continue
        if value:
            number = numbers[value] if value in numbers else int(value, 0)
        numbers[name] = number
        number += 1
    return numbers


ITEMS = item_numbers()


def map_number(name):
    with open(os.path.join(ROOT, "data/maps/map_groups.json")) as f:
        groups = json.load(f)
    for group, key in enumerate(groups["group_order"]):
        if name in groups[key]:
            return group, groups[key].index(name)
    raise KeyError(name)


def objects(map_name):
    with open(os.path.join(ROOT, f"data/maps/{map_name}/map.json")) as f:
        return json.load(f)["object_events"]


class Game(Gba):
    def __init__(self, rom, save=None):
        super().__init__(rom, save)
        nm = os.path.join(os.environ.get("DEVKITARM", "/opt/devkitpro/devkitARM"), "bin/arm-none-eabi-nm")
        lines = subprocess.run([nm, "-C", "-n", os.path.splitext(rom)[0] + ".elf"], capture_output=True, text=True, check=True)
        self.addresses, self.names, self.symbols = [], [], {}
        for line in lines.stdout.splitlines():
            address, kind, name = line.split(None, 2) if len(line.split(None, 2)) == 3 else (0, "", "")
            if kind and kind in "tTdDbBrR":
                self.addresses.append(int(address, 16))
                self.names.append(name.split("::")[-1])
                self.symbols[name.removeprefix("pokeemerald_rust::")] = int(address, 16)
                self.symbols.setdefault(name.split("::")[-1], int(address, 16))

    def number(self, address, size=4):
        return int.from_bytes(self.read(address, size), "little")

    def variable(self, name, offset=0, size=4):
        return self.number(self.symbols[name] + offset, size)

    def function(self, name, offset=0):
        """The name of the function a pointer variable points to."""
        value = self.variable(name, offset)
        if value >> 24 != 8:
            return hex(value)
        return self.names[bisect.bisect_right(self.addresses, value & ~1) - 1]

    @property
    def callback(self):
        return self.function("gMain", 4)

    @property
    def in_battle(self):
        return self.callback.startswith("BattleMainCB2")

    @property
    def in_field(self):
        return "Overworld" in self.callback

    @property
    def busy(self):
        """A script or a menu holds the player."""
        return self.variable("script::LOCK_FIELD_CONTROLS", 0, 1) != 0

    @property
    def map(self):
        save = self.variable("gSaveBlock1Ptr")
        return self.number(save + 4, 1), self.number(save + 5, 1)

    def flag(self, name):
        number = constant("include/constants/flags.h", name)
        return self.number(self.variable("gSaveBlock1Ptr") + 0x1270 + number // 8, 1) >> number % 8 & 1

    def people(self):
        """Map positions of everyone but the player on the screen."""
        found = []
        for i in range(16):
            data = self.read(self.symbols["gObjectEvents"] + 0x24 * i, 0x24)
            x, y = struct.unpack_from("<hh", data, 0x10)
            if data[0] & 1 and data[8] != 0xFF:
                found.append((x - 7, y - 7))
        return found

    def frozen(self, patience=200):
        """The main loop stopped counting frames."""
        before = self.read(self.symbols["gMain"] + 0x1C, 12)
        for _ in range(patience // 10):
            self.run(10)
            if self.read(self.symbols["gMain"] + 0x1C, 12) != before:
                return False
        return True

    def script(self, *commands, frames=30):
        data = b"".join(commands) + END
        self.write(SCRIPT_BUFFER, data)
        self.write(self.symbols["script::GLOBAL_CONTEXT"], struct.pack("<4BII", 0, 1, 0, 0, 0, SCRIPT_BUFFER))
        self.write(self.symbols["script::GLOBAL_STATUS"], b"\0")
        self.write(self.symbols["script::LOCK_FIELD_CONTROLS"], b"\1")
        self.run(frames)

    def warp(self, map_name, x, y):
        self.script(struct.pack("<4BHHB", WARPSILENT, *map_number(map_name), 0xFF, x, y, WAITSTATE), frames=240)

    def new_game(self):
        """Plays from the title screen until the player stands in the new house."""

        def tap(button, times, wait):
            for _ in range(times):
                self.press(button, 5, wait)

        self.run(1000)
        tap("START", 2, 200)
        tap("A", 41, 90)
        self.press("START", 5, 30)
        tap("A", 1, 120)
        tap("A", 45, 60)
        self.run(3000)
        self.press("RIGHT", 40, 60)
        self.press("RIGHT", 40, 200)
        tap("A", 12, 60)
        self.run(300)
        tap("A", 12, 60)
        self.run(200)
        for _ in range(40):
            if self.in_field and not self.busy:
                return
            tap("A", 1, 60)
        raise RuntimeError(f"the new game did not reach the house: {self.callback}, map {self.map}")

    def give_team(self, items=True):
        """Six level 50 Pokémon the Battle Frontier lets in, and what the other places ask for."""
        clear = re.search(r"FLAG_SYS_GAME_CLEAR\s+\(SYSTEM_FLAGS \+ (0x\w+)\)", source("include/constants/flags.h"))
        first = 0x860
        self.script(*(struct.pack("<BH", SETFLAG, first + n) for n in (0, 1, int(clear.group(1), 16))))
        self.write(self.symbols["gPlayerPartyCount"], b"\0")
        self.write(self.symbols["gPlayerParty"], bytes(600))
        team = [
            ("SWAMPERT", "LEFTOVERS"),
            ("GARDEVOIR", "SCOPE_LENS"),
            ("BRELOOM", "QUICK_CLAW"),
            ("MANECTRIC", "LUM_BERRY"),
            ("FLYGON", "KINGS_ROCK"),
            ("MILOTIC", "SHELL_BELL"),
        ]
        for name, item in team:
            held = ITEMS["ITEM_" + item] if items else 0
            self.script(struct.pack("<BHBHIIB", GIVEMON, species(name), 50, held, 0, 0, 0), frames=10)
        for item in ("COIN_CASE", "POKEBLOCK_CASE"):
            self.script(struct.pack("<BHH", ADDITEM, ITEMS["ITEM_" + item], 1), frames=10)
        for item in ("CHERI_BERRY", "ORAN_BERRY", "SITRUS_BERRY"):
            self.script(struct.pack("<BHH", ADDITEM, ITEMS["ITEM_" + item], 20), frames=10)
        self.script(struct.pack("<BH", ADDCOINS, 5000))
        assert self.variable("gPlayerPartyCount", 0, 1) == 6

    def wild_battle(self, name, level):
        """Starts a wild battle and waits for the FIGHT/BAG menu."""
        self.script(struct.pack("<BHBHBB", SETWILDBATTLE, species(name), level, 0, DOWILDBATTLE, WAITSTATE))
        for _ in range(200):
            if self.choosing_action:
                self.run(60)
                return
            self.press("B", 3, 12)
        raise RuntimeError(f"no battle menu: {self.callback}")

    @property
    def choosing_action(self):
        return self.function("gBattlerControllerFuncs") == "HandleInputChooseAction"

    def set_battler(self, battler, move=None, hp=None):
        address = self.symbols["gBattleMons"] + 0x58 * battler
        if move is not None:
            self.write(address + 0x0C, struct.pack("<4H", *[move] * 4))
            self.write(address + 0x24, bytes([40] * 4))
        if hp is not None:
            self.write(address + 0x28, struct.pack("<H", hp))
