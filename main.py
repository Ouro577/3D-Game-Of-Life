import os
import time
from typing import Literal

from ursina import Color, EditorCamera, Entity, Ursina, color, window

available_types: list[list] = [[".", "..", "..."], [" |", " \\", " —", " /"]]


def clear() -> None:
    os.system("cls" if os.name == "nt" else "clear")


program_questions = [
    {
        "name": "Dimensions",
        "questions": [
            {
                "prompt": "Enter the Width (x) of the world (Default: 20): ",
                "type": "int",
                "default": 20,
            },
            {
                "prompt": "Enter the Height (y) of the world (Default: 20): ",
                "type": "int",
                "default": 20,
            },
            {
                "prompt": "Enter the Depth (z) of the world (Default: 20): ",
                "type": "int",
                "default": 20,
            },
        ],
    },
    {
        "name": "Appearance | Choosing a non-existing option will result in the default value being used",
        "questions": [
            {
                "prompt": "Choose the color of ALIVE cells ('1' for White, '2' for Red, '3' for Blue): ",
                "type": "int",
                "default": 1,
            },
            {
                "prompt": "Choose the color of the Background (Dead cells are not drawn), ('1' for Black, '2' for Green, '3' for Yellow): ",
                "type": "int",
                "default": 1,
            },
        ],
    },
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


def ask_questions() -> list[int]:
    clear()
    answers = []
    user_input = input(
        "Enter 'skip' to skip all questions and select the default values, else press enter: "
    )

    if user_input.lower() == "skip":
        for section in program_questions:
            for question in section["questions"]:
                answers.append(question["default"])
        return answers

    for section in program_questions:
        for question in section["questions"]:
            error = ""
            while True:
                clear()
                print(f"|~~~ {section['name']} ~~~|")
                if error:
                    print(error)
                answer = input(question["prompt"])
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


def load_text(needed_repeatings: int, text: str, type: Literal[1, 2]) -> None:
    selected_type = available_types[type - 1]
    repeated = 0
    while not (repeated >= (needed_repeatings * len(selected_type))):
        time.sleep(0.15)
        clear()
        print(f"{text}{selected_type[repeated % len(selected_type)]}")
        repeated += 1


def manage_answers(answers: list) -> tuple:
    world_dimensions = tuple(answers[0:3])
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

    return world_dimensions, alive_color, background_color


def create_world(dimensions: list[int]) -> list[list[list[int]]]:
    [world_x, world_y, world_z] = [dimensions[0], dimensions[1], dimensions[2]]
    world = [
        [[0 for z in range(world_z)] for y in range(world_y)] for x in range(world_x)
    ]
    # world = [[[0, 0, 0],[0, 0, 0],[0, 0, 0]], [[0, 0, 0],[0, 0, 0],[0, 0, 0]], [[0, 0, 0],[0, 0, 0],[0, 0, 0]]] (only if all dimensions == 3)
    # btw the full size of the world is is x*y*z, so by default its already 8000 cells

    # tho now, i had an idea, that there would be render distance !!!
    return world


class World:
    def __init__(
        self,
        dimensions: tuple[int, int, int],
        alive_color: Color,
        background_color: Color,
        grid: list[list[list[int]]],
    ):
        self.dimensions = dimensions
        self.alive_color = alive_color
        self.background_color = background_color
        self.grid = grid
        self.cells_to_render: list[tuple[int, int, int]] = []

    def flip_cell(self, cell_dimensions: list[int]) -> None:
        if self.grid[cell_dimensions[0]][cell_dimensions[1]][cell_dimensions[2]] == 0:
            self.grid[cell_dimensions[0]][cell_dimensions[1]][cell_dimensions[2]] = 1
        else:
            self.grid[cell_dimensions[0]][cell_dimensions[1]][cell_dimensions[2]] = 0


def Setup():
    # Welcomes the user and setups the environment
    print("Welcome to Conway's Game of Life!")
    load_text(5, "Initializing the environment", 1)
    input("Press Enter to start Game of Life in 3D ")
    answers = ask_questions()
    world_dimensions, alive_color, background_color = manage_answers(answers)
    return World(
        world_dimensions, alive_color, background_color, create_world(world_dimensions)
    )


def manual_cell_setup(world: World) -> list[tuple[int, int, int]]:
    should_exit_loop = False
    while not should_exit_loop:
        clear()


def predefined_cell_setup(world: World) -> list[tuple[int, int, int]]:
    should_exit_loop = False
    while not should_exit_loop:
        clear()
        print("Patterns to choose from: ")
        for i in range(len(available_patterns)):
            print(f"1. {available_patterns[i]['name']}")
        user_input = int(input("Enter the number of a pattern: "))
        try:
            return available_patterns[user_input - 1]["cells"]
        except ValueError:
            print("A pattern with that number does not exits.")


def SetupPattern(world: World) -> list[tuple[int, int, int]]:
    should_exit_loop = False
    while not should_exit_loop:
        clear()
        print("To Start the simulation, you need to have a pattern of alive cells.")
        print("1. Use a pre-defined pattern - Recommended & Default")
        print("2. Manually set alive cells - Advanced\n")
        choice = int(input("Enter option: "))
        match choice:
            case 2:
                return manual_cell_setup(world)
            case _:
                return predefined_cell_setup(world)


def search_and_rescue(world: World) -> None:
    world.cells_to_render = SetupPattern(world)
    for i in range(len(world.cells_to_render)):
        world.flip_cell(world.cells_to_render[i])


def Runtime(world: World) -> None:
    search_and_rescue(
        world,
    )
    # app = Ursina()
    # window.color = world.background_color
    # Entity(model="cube", color=world.alive_color)
    # EditorCamera()
    # app.run()


def main() -> None:
    world = Setup()
    Runtime(world)


if __name__ == "__main__":
    main()
