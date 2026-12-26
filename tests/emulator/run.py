#!/usr/bin/env python3
"""Plays the built ROM on mGBA and fails if the game freezes or a place does not work.

    tests/emulator/run.py save
    tests/emulator/run.py moves [PART/PARTS]
    tests/emulator/run.py places [NAME ...]

Every run starts from a new game, so no save file is needed. Screenshots of
failures are written to build/emulator-tests/.
"""

import argparse
import os
import random
import struct
import sys
from concurrent.futures import ProcessPoolExecutor

from game import ROOT, SETVAR, Game, constant, map_number, objects

OUT = os.path.join(ROOT, "build", "emulator-tests")
SPLASH = 150
LAST_MOVE = 354


def started_game(rom, items=True):
    game = Game(rom)
    game.new_game()
    game.give_team(items)
    return game


# --- save -------------------------------------------------------------------


def test_save(rom):
    """Saves from the start menu, boots again and continues in the same place."""
    game = started_game(rom)
    place = game.map
    game.press("START", 4, 60)
    # POKéDEX, POKéMON, BAG, player, SAVE
    for _ in range(4):
        game.press("DOWN", 4, 20)
    for _ in range(4):
        game.press("A", 4, 150)
    game.run(900)
    save = game.save_memory()
    if save.count(0xFF) > len(save) * 0.9:
        game.screenshot(os.path.join(OUT, "save.png"))
        return ["nothing was saved"]

    again = Game(rom, save)
    again.run(1000)
    again.press("START", 5, 200)
    again.press("START", 5, 200)
    again.press("A", 5, 100)
    again.press("A", 5, 600)
    if not again.in_field or again.map != place or again.variable("gPlayerPartyCount", 0, 1) != 6:
        again.screenshot(os.path.join(OUT, "save.png"))
        return [f"continued in {again.callback}, map {again.map} instead of {place}"]
    return []


# --- moves ------------------------------------------------------------------


def play_moves(rom, moves):
    game = started_game(rom)
    game.wild_battle("SNORLAX", 50)
    menu = game.save_state()
    problems = []
    for move in moves:
        game.load_state(menu)
        game.write(game.symbols["gRngValue"], struct.pack("<I", 0x1234567 + move))
        game.set_battler(0, move, 100)
        game.set_battler(1, SPLASH, 200)
        game.press("A", 3, 20)
        game.press("A", 3, 60)
        for _ in range(1000):
            # some messages wait for a button
            game.press("B", 2, 6)
            if game.choosing_action or not game.in_battle:
                break
            if "Party" in game.callback or game.function("gBattlerControllerFuncs") == "WaitForMonSelection":
                break
        else:
            state = "frozen" if game.frozen() else "still going"
            game.screenshot(os.path.join(OUT, f"move{move}.png"))
            problems.append(f"move {move}: the turn did not end ({state}, {game.function('gBattlescriptCurrInstr')})")
    return problems


def test_moves(rom, part):
    index, parts = map(int, part.split("/"))
    moves = list(range(1, LAST_MOVE + 1))[index - 1 :: parts]
    workers = os.cpu_count()
    print(f"{len(moves)} moves")
    return in_parallel(play_moves, [(rom, moves[i::workers]) for i in range(workers)])


# --- places -----------------------------------------------------------------

BATTLE = "BattleMainCB2"
FRONTIER = "BattleFrontier_Battle"
PARTNER_ROOM = "BattleFrontier_BattleTowerMultiPartnerRoom"

# name: (map, x and y of the one to talk to, what has to be seen)
PLACES = {
    "tower": (FRONTIER + "TowerLobby", 6, 5, BATTLE),
    "tower_doubles": (FRONTIER + "TowerLobby", 10, 5, BATTLE),
    "tower_multi": (FRONTIER + "TowerLobby", 14, 5, BATTLE),
    "dome": (FRONTIER + "DomeLobby", 5, 10, BATTLE),
    "dome_doubles": (FRONTIER + "DomeLobby", 17, 10, BATTLE),
    "palace": (FRONTIER + "PalaceLobby", 5, 6, BATTLE),
    "palace_doubles": (FRONTIER + "PalaceLobby", 19, 6, BATTLE),
    "pyramid": (FRONTIER + "PyramidLobby", 7, 12, BATTLE),
    "arena": (FRONTIER + "ArenaLobby", 7, 7, BATTLE),
    "factory": (FRONTIER + "FactoryLobby", 4, 7, BATTLE),
    "factory_doubles": (FRONTIER + "FactoryLobby", 14, 7, BATTLE),
    "pike": (FRONTIER + "PikeLobby", 5, 5, BATTLE),
    "trainer_hill": ("TrainerHill_Entrance", 9, 5, BATTLE),
    "tent_fallarbor": ("FallarborTown_BattleTentLobby", 6, 5, BATTLE),
    "tent_verdanturf": ("VerdanturfTown_BattleTentLobby", 6, 5, BATTLE),
    "tent_slateport": ("SlateportCity_BattleTentLobby", 6, 5, BATTLE),
    "contest": ("LilycoveCity_ContestLobby", 14, 2, "CB2_ShowContestResults"),
    "blender_1": ("LilycoveCity_ContestLobby", 27, 5, "CB2_EndBlenderGame"),
    "blender_2": ("LilycoveCity_ContestLobby", 27, 9, "CB2_EndBlenderGame"),
    "blender_3": ("LilycoveCity_ContestLobby", 23, 9, "CB2_EndBlenderGame"),
    "roulette": ("MauvilleCity_GameCorner", 14, 8, "CB2_Roulette"),
}

KEYS = ["A", "B", "UP", "DOWN", "LEFT", "RIGHT"]
TALKING = [30, 1, 1, 1, 0, 0]
WALKING = [6, 1, 9, 3, 4, 4]
FIGHTING = [14, 2, 1, 1, 1, 1]
SWITCHING = [7, 7, 5, 1, 1, 0]
IN_A_MENU = [10, 1, 2, 4, 1, 1]
APPEALING = [12, 1, 2, 2, 0, 0]
DOME_MENU = [12, 0, 1, 8, 0, 0]
# Enters three Pokémon and confirms.
PICK_TEAM = ["A", "A", "DOWN", "A", "A", "DOWN", "A", "A", "A"]


class Player:
    """Talks to the one in charge of a place and then plays with weighted random keys."""

    def __init__(self, game, name, seed):
        self.game = game
        self.name = name
        self.random = random.Random(seed)
        self.lobby, self.x, self.y, self.goal = PLACES[name]
        self.lobby_map = map_number(self.lobby)
        self.partner_map = map_number(PARTNER_ROOM)
        self.partners = [(o["x"], o["y"]) for o in objects(PARTNER_ROOM) if "Partner" in o["script"].split("_")[-1]]
        guide = next(o for o in objects(PARTNER_ROOM) if o["script"].endswith("Attendant"))
        self.partner_guide = (guide["x"], guide["y"] + 1)
        self.dome_room = map_number(FRONTIER + "DomePreBattleRoom")
        self.distance = 2
        self.battles = 0
        self.picks = 0
        self.idle = 0

    def talk(self, map_name, x, y):
        self.game.warp(map_name, x, y)
        self.game.press("UP", 4, 20)
        self.game.press("A", 4, 30)

    def enter(self):
        if self.name == "trainer_hill":
            # Registration starts by walking onto the square next to the counter.
            self.game.warp(self.lobby, self.x, self.y + 3)
            for _ in range(4):
                self.game.press("UP", 16, 20)
                if self.game.busy:
                    return True
            return False
        for self.distance in (2, 1):
            self.talk(self.lobby, self.x, self.y + self.distance)
            if self.game.busy:
                return True
        return False

    def weights(self):
        game = self.game
        if game.in_battle:
            return FIGHTING
        if game.callback.startswith("CB2_Contest"):
            return APPEALING
        if game.in_field:
            if game.busy:
                return DOME_MENU if game.map == self.dome_room else TALKING
            return WALKING
        if self.battles and game.callback in ("CB2_UpdatePartyMenu", "MainCB2"):
            return SWITCHING
        return IN_A_MENU

    def go_back(self):
        """Walks up to someone when the player is left standing around."""
        game = self.game
        if not game.in_field or game.busy:
            return
        self.idle += 1
        if self.idle < 7:
            return
        self.idle = 0
        if self.name == "trainer_hill":
            floor = "TrainerHill_1F"
            if game.map != map_number(floor):
                game.warp(floor, 2, 3)
            elif people := game.people():
                x, y = self.random.choice(people)
                self.talk(floor, x, y + 1)
        elif game.map == self.lobby_map:
            self.talk(self.lobby, self.x, self.y + self.distance)
        elif game.map == self.partner_map:
            if game.flag("FLAG_CHOSEN_MULTI_BATTLE_NPC_PARTNER"):
                self.talk(PARTNER_ROOM, *self.partner_guide)
            else:
                x, y = self.random.choice(self.partners)
                self.talk(PARTNER_ROOM, x, y + 1)

    def next_key(self):
        game = self.game
        if game.callback == "CB2_UpdatePartyMenu" and not self.battles and self.picks < 60:
            self.picks += 1
            return PICK_TEAM[(self.picks - 1) % len(PICK_TEAM)], 45
        if game.in_field:
            self.picks = 0
            if game.busy and game.map == self.partner_map:
                # The question whether to team up starts on NO.
                return self.random.choice(["A", "A", "UP"]), 16
        return self.random.choices(KEYS, self.weights())[0], self.random.choice((8, 16, 30))

    def play(self, steps):
        """Returns a problem, or None when the goal was reached and play went on without a freeze."""
        game = self.game
        if not self.enter():
            return "nobody answered"
        reached, was_in_battle, seen = False, False, set()
        for step in range(steps):
            self.go_back()
            key, wait = self.next_key()
            game.press(key, 16 if game.in_field and not game.busy else 4, wait)
            if game.in_battle:
                self.battles += not was_in_battle
                for foe in (1, 3):
                    if game.number(game.symbols["gBattleMons"] + 0x58 * foe + 0x28, 2) > 1:
                        game.set_battler(foe, hp=1)
            was_in_battle = game.in_battle
            seen.add(game.callback)
            reached = reached or self.goal in seen
            if step % 16 == 0 and game.frozen():
                return f"froze in {game.callback}, map {game.map}, script {game.function('gBattlescriptCurrInstr')}"
        return None if reached else f"never reached {self.goal}; saw {', '.join(sorted(seen))}"


def play_place(rom, name, steps=2500, tries=3):
    game = started_game(rom, items=name != "pyramid")
    if name == "trainer_hill":
        active = constant("include/constants/vars.h", "VAR_TRAINER_HILL_IS_ACTIVE")
        game.script(struct.pack("<BHH", SETVAR, active, 0))
    start = game.save_state()
    for seed in range(tries):
        game.load_state(start)
        player = Player(game, name, seed)
        problem = player.play(steps)
        if problem is None:
            print(f"{name}: ok, {player.battles} battles", flush=True)
            return []
        game.screenshot(os.path.join(OUT, f"{name}_{seed}.png"))
        if problem.startswith("froze"):
            break
    return [f"{name}: {problem}"]


# --- running ----------------------------------------------------------------


def in_parallel(function, jobs):
    with ProcessPoolExecutor(os.cpu_count()) as pool:
        futures = [pool.submit(function, *job) for job in jobs]
        return [problem for future in futures for problem in future.result()]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("test", choices=["save", "moves", "places"])
    parser.add_argument("what", nargs="*")
    parser.add_argument("--rom", default=os.path.join(ROOT, "pokeemerald_modern.gba"))
    args = parser.parse_args()
    os.makedirs(OUT, exist_ok=True)

    if args.test == "save":
        problems = test_save(args.rom)
    elif args.test == "moves":
        problems = test_moves(args.rom, args.what[0] if args.what else "1/1")
    else:
        problems = in_parallel(play_place, [(args.rom, name) for name in args.what or PLACES])

    for problem in problems:
        print("FAILED", problem)
    if not problems:
        print("all fine")
    sys.exit(bool(problems))


if __name__ == "__main__":
    main()
