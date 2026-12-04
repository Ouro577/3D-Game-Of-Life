import os
import time

available_types = [[".", "..", "..."],[" |", " \\", " —", " /"]]

questions = [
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

def ask_questions(questions):
    ...

def load_text(needed_repeatings, text, type):
    selected_type = available_types[type-1]
    repeated = 0
    while not (repeated >= (needed_repeatings * len(selected_type))):
        time.sleep(0.15)
        os.system("cls" if os.name == "nt" else "clear")
        print(f"{text}{selected_type[repeated % len(selected_type)]}")
        repeated += 1

world = [[[0, 0, 0],[0, 0, 0],[0, 0, 0]],[[0, 0, 0],[0, 0, 0],[0, 0, 0]],[[0, 0, 0],[0, 0, 0],[0, 0, 0]]]


def main():
    print("Welcome to Conway's Game of Life!")
    load_text(5, "Initializing the environment", 1)
    input("Press Enter to start ")

if __name__ == "__main__":
    main()