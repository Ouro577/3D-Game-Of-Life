import os
import time
from ursina import Ursina, Entity, color, EditorCamera, window
from typing import Literal

available_types: list[list] = [[".", "..", "..."],[" |", " \\", " —", " /"]]

def clear() -> None:
    os.system("cls" if os.name == "nt" else "clear")

program_questions = [
    {
        "name": "Dimensions",
        "questions": [
            {"prompt": "Enter the Width (x) of the world (Default: 20): ", "type": "int", "default": 20},
            {"prompt": "Enter the Height (y) of the world (Default: 20): ", "type": "int", "default": 20},
            {"prompt": "Enter the Depth (z) of the world (Default: 20): ", "type": "int", "default": 20}
        ]
    },
    {
        "name": "Appearance | Choosing a non-existing option will result in the default value being used",
        "questions": [
            {"prompt": "Choose the color of ALIVE cells ('1' for White, '2' for Red, '3' for Blue): ", "type": "int", "default": 1},
            {"prompt": "Choose the color of the Background (Dead cells are not drawn), ('1' for Black, '2' for Green, '3' for Yellow): ", "type": "int", "default": 1}
        ]
    }
]

def ask_questions() -> list:
    clear()
    answers = []
    user_input = input("Enter 'skip' to skip all questions and select the default values, else press enter: ")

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
    selected_type = available_types[type-1]
    repeated = 0
    while not (repeated >= (needed_repeatings * len(selected_type))):
        time.sleep(0.15)
        clear()
        print(f"{text}{selected_type[repeated % len(selected_type)]}")
        repeated += 1

def manage_answers(answers: list) -> tuple:
    world_dimensions = answers[0:3]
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
    world = [[[0 for z in range(world_z)] for y in range(world_y)] for x in range(world_x)]
    # world = [[[0, 0, 0],[0, 0, 0],[0, 0, 0]], [[0, 0, 0],[0, 0, 0],[0, 0, 0]], [[0, 0, 0],[0, 0, 0],[0, 0, 0]]] (only if all dimensions == 3)
    # btw the full size of the world is is x*y*z, so by default its already 8000 cells

    # tho now, i had an idea, that there would be render distance !!!
    return world

def flip_cell(cell_dimensions: list[int], world: list[list[list[int]]]) -> None:
    if world[cell_dimensions[0]][cell_dimensions[1]][cell_dimensions[2]] == 0:
        world[cell_dimensions[0]][cell_dimensions[1]][cell_dimensions[2]] = 1
    else:
        world[cell_dimensions[0]][cell_dimensions[1]][cell_dimensions[2]] = 0

def manage_cells(cell_dimensions: list[int], world: list[list[list[int]]], action_type: Literal["flip"]) -> None:
    match action_type:
        case "flip":
            flip_cell(cell_dimensions, world)
            
def greet_user() -> None:
    print("Welcome to Conway's Game of Life!")
    load_text(5, "Initializing the environment", 1)
    input("Press Enter to start Game of Life in 3D ")

def main() -> None:
    greet_user()
    answers = ask_questions()
    world_dimensions, alive_color, background_color = manage_answers(answers)
    world = create_world(world_dimensions)
    app = Ursina()
    window.color = background_color
    Entity(model="cube", color=alive_color)
    EditorCamera()
    app.run()

if __name__ == "__main__":
    main()