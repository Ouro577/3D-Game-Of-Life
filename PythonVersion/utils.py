import os
import time as utils_time
from typing import Literal


def clear() -> None:
    os.system("cls" if os.name == "nt" else "clear")


def load_text(needed_repeatings: int, text: str, type: Literal[1, 2]) -> None:
    available_types: list[list] = [[".", "..", "..."], [" |", " \\", " —", " /"]]
    selected_type = available_types[type - 1]
    repeated = 0
    while not (repeated >= (needed_repeatings * len(selected_type))):
        utils_time.sleep(0.15)
        clear()
        print(f"{text}{selected_type[repeated % len(selected_type)]}")
        repeated += 1
