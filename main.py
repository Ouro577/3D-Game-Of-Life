import os
import time

available_types = [[".", "..", "..."],[" |", " \\", " —", " /"]]

def clear():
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
        "name": "Appearance",
        "questions": [
            {"prompt": "Choose the color of ALIVE cells ('1' for White, '2' for Red, '3' for Blue): ", "type": "int", "default": 1},
            {"prompt": "Choose the color of the Background (Dead cells are not drawn), ('1' for Black, '2' for Green, '3' for Yellow): ", "type": "int", "default": 1}
        ]
    }
]

def ask_questions():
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


def load_text(needed_repeatings, text, type):
    selected_type = available_types[type-1]
    repeated = 0
    while not (repeated >= (needed_repeatings * len(selected_type))):
        time.sleep(0.15)
        clear()
        print(f"{text}{selected_type[repeated % len(selected_type)]}")
        repeated += 1

def manage_answers(answers):
    world_dimensions = answers[0:3]
    alive_color = answers[3]
    background_color = answers[4]
    return world_dimensions, alive_color, background_color

def create_world(dimensions):
    [world_x, world_y, world_z] = [dimensions[0], dimensions[1], dimensions[2]]
    world = [[[0 for z in range(world_z)] for y in range(world_y)] for x in range(world_x)]
    # world = [[[0, 0, 0],[0, 0, 0],[0, 0, 0]], [[0, 0, 0],[0, 0, 0],[0, 0, 0]], [[0, 0, 0],[0, 0, 0],[0, 0, 0]]] (only if all dimensions == 3)
    # btw the full size of the world is is x*y*z, so by default its already 8000 cells

    # tho now, i had an idea, that there would be render distance !!!
    return world

def main():
    print("Welcome to Conway's Game of Life!")
    load_text(5, "Initializing the environment", 1)
    input("Press Enter to start Game of Life in 3D ")
    answers = ask_questions()
    world_dimensions, alive_color, background_color = manage_answers(answers)
    world = create_world(world_dimensions)
    print(world)

if __name__ == "__main__":
    main()