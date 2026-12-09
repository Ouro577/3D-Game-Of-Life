from ursina import (
    Color,
    EditorCamera,
    Entity,
    Ursina,
    color,
    destroy,
    time,
    window,
)

from PythonVersion.utils import *

program_questions = [
    {
        "name": "Dimensions | Invalid input will ask again, Enter selects the default",
        "questions": [
            {
                "prompt": (
                    "Enter the width of the world (x).\n"
                    "The world extends from -x to x and 0 counts as a cell.\n\n"
                    "Suggested sizes:\n"
                    "  21  ->  -10 ... 10\n"
                    "  51  ->  -25 ... 25\n"
                    "  101 ->  -50 ... 50\n\n"
                    "Press Enter for the default (20): "
                ),
                "type": "int",
                "default": 20,
            },
            {
                "prompt": (
                    "Enter the height of the world (y).\n"
                    "Same sizes as the width, press Enter for the default (20): "
                ),
                "type": "int",
                "default": 20,
            },
            {
                "prompt": (
                    "Enter the depth of the world (z).\n"
                    "Same sizes as the width, press Enter for the default (20): "
                ),
                "type": "int",
                "default": 20,
            },
        ],
    },
    {
        "name": "Appearance | A non-existing option selects the default",
        "questions": [
            {
                "prompt": (
                    "Choose the color of ALIVE cells:\n"
                    "  1. White (Default)\n"
                    "  2. Red\n"
                    "  3. Blue\n\n"
                    "Enter a number: "
                ),
                "type": "int",
                "default": 1,
            },
            {
                "prompt": (
                    "Choose the color of the background (dead cells are not drawn):\n"
                    "  1. Black (Default)\n"
                    "  2. Green\n"
                    "  3. Yellow\n\n"
                    "Enter a number: "
                ),
                "type": "int",
                "default": 1,
            },
        ],
    },
    {
        "name": "Rules | A non-existing option selects the default",
        "questions": [
            {
                "prompt": (
                    "Choose the rule set. Different rules give different behavior:\n"
                    "  1. 4555 (Default & Recommended)\n"
                    "  2. 5766\n"
                    "  3. 5655\n"
                    "  4. 6855\n\n"
                    "Enter a number: "
                ),
                "type": "int",
                "default": 1,
            }
        ],
    },
]

available_rules = [
    {"rule_set_name": "4555", "rules": {"survive": (4, 5), "birth": (5, 5)}, "id": 1},
    {"rule_set_name": "5766", "rules": {"survive": (5, 7), "birth": (6, 6)}, "id": 2},
    {"rule_set_name": "5655", "rules": {"survive": (5, 6), "birth": (5, 5)}, "id": 3},
    {"rule_set_name": "6855", "rules": {"survive": (6, 8), "birth": (5, 5)}, "id": 4},
]

available_patterns = [
    {
        "name": "Glider",
        "coordinates": (0, 0, 0),
        "cells": [
            (0, 0, 1),
            (0, 0, 2),
            (1, 0, 0),
            (1, 1, 1),
            (1, 1, 2),
            (2, 0, 0),
            (2, 1, 1),
            (2, 1, 2),
            (3, 0, 1),
            (3, 0, 2),
        ],
    }
]


def ask_questions(questions: list[dict]) -> list[int]:
    clear()
    answers = []
    user_input = input(
        "Enter 'skip' to skip all questions and select the default values, else press enter: "
    )

    if user_input.lower() == "skip":
        for section in questions:
            for question in section["questions"]:
                answers.append(question["default"])
        return answers

    for section in questions:
        for question in section["questions"]:
            error = ""
            while True:
                clear()
                print(f"|~~~ {section['name']} ~~~|")
                if error:
                    print(error)
                answer: str | int = input(question["prompt"])
                if answer == "":
                    answer = question["default"]
                try:
                    if question["type"] == "int":
                        answer = int(answer)
                except ValueError:
                    error = "Invalid input, enter a valid value."
                    continue
                answers.append(answer)
                break
    return answers


def manage_answers(
    answers: list,
) -> tuple[
    tuple[int, int, int],
    tuple[int, int, int],
    Color,
    Color,
    list[list[int, int], list[int, int]],
]:
    sizes = answers[0:3]
    max_world_dimensions = tuple(size - size // 2 - 1 for size in sizes)
    min_world_dimensions = tuple(-(size // 2) for size in sizes)
    alive_color = answers[3]
    match alive_color:
        case 2:
            alive_color = color.red
        case 3:
            alive_color = color.blue
        case _:
            alive_color = color.white

    background_color = answers[4]
    match background_color:
        case 2:
            background_color = color.green
        case 3:
            background_color = color.yellow
        case _:
            background_color = color.black

    rules_set_id = answers[5]
    match rules_set_id:
        case 2:
            rules = available_rules[2 - 1]["rules"].values()
        case 3:
            rules = available_rules[3 - 1]["rules"].values()
        case 4:
            rules = available_rules[4 - 1]["rules"].values()
        case _:
            rules = available_rules[1 - 1]["rules"].values()

    return (
        max_world_dimensions,
        min_world_dimensions,
        alive_color,
        background_color,
        rules,
    )


class World:
    def __init__(
        self,
        max_dimensions: tuple[int, int, int],
        min_dimensions: tuple[int, int, int],
        alive_color: Color,
        background_color: Color,
        rules: list[tuple[int, int], tuple[int, int]],
    ):
        self.rules = rules
        self.max_dimensions = max_dimensions
        self.min_dimensions = min_dimensions
        self.alive_color = alive_color
        self.background_color = background_color
        self.cells_to_render: list[tuple[int, int, int]] = []
        self.alive: set[tuple[int, int, int]] = set()
        self.entities = []
        self.border_color = Color(
            1 - self.alive_color.r, 1 - self.alive_color.g, 1 - self.alive_color.b, 0.5
        )

    def flip_cell(self, cell_dimensions: tuple[int, int, int]) -> None:
        position = tuple(cell_dimensions)
        if not self.in_bounds(position):
            raise ValueError(f"Cell {position} is out of bounds ;(")
        if position in self.alive:
            self.alive.remove(position)
        else:
            self.alive.add(position)

    def in_bounds(self, position: tuple[int, int, int]) -> bool:
        x, y, z = position
        match x, y, z:
            case x, y, z if (
                self.min_dimensions[0] <= x <= self.max_dimensions[0]
                and self.min_dimensions[1] <= y <= self.max_dimensions[1]
                and self.min_dimensions[2] <= z <= self.max_dimensions[2]
            ):
                return True
            case _:
                return False

    def render_cells(self) -> None:
        for cell in self.alive:
            holder = Entity(position=cell)
            Entity(
                parent=holder,
                model="cube",
                color=self.alive_color,
                scale=0.98,
            )
            border = Entity(
                parent=holder,
                model="wireframe_cube",
                color=self.border_color,
            )
            border.model.setRenderModeThickness(3)
            self.entities.append(holder)

    def count_neighbors(self, position: tuple[int, int, int]) -> int:
        x, y, z = position
        count = 0
        for dx in [-1, 0, 1]:
            for dy in [-1, 0, 1]:
                for dz in [-1, 0, 1]:
                    if dx == 0 and dy == 0 and dz == 0:
                        continue
                    neighbour = (x + dx, y + dy, z + dz)
                    if neighbour in self.alive:
                        count += 1
        return count

    def next_generation(self) -> None:
        candidates = set()
        for cell in self.alive:
            candidates.add(cell)
            x, y, z = cell
            for dx in [-1, 0, 1]:
                for dy in [-1, 0, 1]:
                    for dz in [-1, 0, 1]:
                        if dx == 0 and dy == 0 and dz == 0:
                            continue
                        neighbour = (x + dx, y + dy, z + dz)
                        if self.in_bounds(neighbour):
                            candidates.add(neighbour)
        new_alive = set()
        for cell in candidates:
            neighbours_count = self.count_neighbors(cell)
            if (
                cell in self.alive
                and self.rules[0][0] <= neighbours_count <= self.rules[0][1]
            ) or (
                cell not in self.alive
                and self.rules[1][0] <= neighbours_count <= self.rules[1][1]
            ):
                new_alive.add(cell)
        self.alive = new_alive

    def clear_cells(self) -> None:
        for entity in self.entities:
            for child in list(entity.children):
                destroy(child)
            destroy(entity)
        self.entities.clear()


def Setup():
    # Welcomes the user and setups the environment
    print("Welcome to Conway's Game of Life!")
    load_text(5, "Initializing the environment", 1)
    input("Press Enter to start Game of Life in 3D ")
    answers = ask_questions(program_questions)

    max_dimensions, min_dimensions, alive_color, background_color, rules = (
        manage_answers(answers)
    )
    return World(max_dimensions, min_dimensions, alive_color, background_color, rules)


def manual_cell_setup(world: World) -> list[tuple[int, int, int]]:
    should_exit_loop = False
    cells_to_render = []
    while not should_exit_loop:
        clear()
        print(
            "Format: 'x, y, z', ! These dimensions are not in a module, ( they have negative values ) !"
        )
        user_input = input("Show more examples? [N/y]: ")
        match user_input:
            case "y" | "Y" | "yes" | "Yes":
                input("Eg.: '-1, -1, -1', '2, -1, 3', '0, 0, 3'")

            case _:
                ...
        while True:
            clear()
            print("To exit & save manual entries press enter without typing anything")
            print("To see the current manual entries type 'peek' and press enter")
            user_input = input("Enter coordinates <x, y, z>, : ")
            match user_input:
                case "":
                    return cells_to_render
                case "peek":
                    input(cells_to_render)
                    continue

            user_input = user_input.split(", ")
            try:
                new_cell: tuple[int, int, int] = (
                    int(user_input[0]),
                    int(user_input[1]),
                    int(user_input[2]),
                )
            except (ValueError, IndexError):
                input("Invalid format, use 'x, y, z' with whole numbers. Press Enter ")
                continue
            if new_cell in cells_to_render:
                user_input = input("This cell is already alive, kill it? [N/y]: ")
                match user_input:
                    case "y" | "Y" | "yes" | "Yes":
                        cells_to_render.remove(new_cell)
                        continue
                    case _:
                        continue
            cells_to_render.append(new_cell)


def predefined_cell_setup(world: World) -> list[tuple[int, int, int]]:
    should_exit_loop = False
    error = ""
    while not should_exit_loop:
        clear()
        print("Patterns to choose from: ")
        for i in range(len(available_patterns)):
            print(f"{i + 1}. {available_patterns[i]['name']}")
        if error:
            print(error)
        try:
            user_input = int(input("Enter the number of a pattern: "))
        except ValueError:
            error = "Enter a number."
            continue
        if 1 <= user_input <= len(available_patterns):
            return available_patterns[user_input - 1]["cells"]
        error = "A pattern with that number does not exist."


def SetupPattern(world: World) -> list[tuple[int, int, int]]:
    should_exit_loop = False
    while not should_exit_loop:
        clear()
        print("To Start the simulation, you need to have a pattern of alive cells.")
        print("1. Use a pre-defined pattern - Recommended & Default")
        print("2. Manually set alive cells - Advanced\n")
        try:
            choice = int(input("Enter option: "))
        except ValueError:
            choice = 1
        match choice:
            case 2:
                return manual_cell_setup(world)
            case _:
                return predefined_cell_setup(world)


def search_and_rescue(world: World) -> None:
    world.cells_to_render = SetupPattern(world)
    skipped = []
    for cell in world.cells_to_render:
        try:
            world.flip_cell(cell)
        except ValueError:
            skipped.append(cell)
    if skipped:
        clear()
        print(f"These cells are outside the world and were skipped: {skipped}")
        input("Press Enter to continue ")


def Runtime(world: World) -> None:
    search_and_rescue(
        world,
    )
    app = Ursina()
    window.color = world.background_color
    world.render_cells()
    ticker = time.time()

    def tick():
        nonlocal ticker
        if time.time() - ticker >= 1:
            world.clear_cells()
            world.next_generation()
            world.render_cells()
            ticker = time.time()

    Entity(update=tick)
    EditorCamera()
    app.run()


def main() -> None:
    world = Setup()
    Runtime(world)


if __name__ == "__main__":
    main()
