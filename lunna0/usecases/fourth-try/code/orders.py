"""Gives numbers to orders. In real life a race like this one ends one way or the other by chance.
Here the file `luck` says how the next ones end, so that this demo is the same each time."""


def in_time():
    """Has the first order written its number before the second one reads it?"""
    with open("luck", "r+") as file:
        first, *rest = file.read().split()
        file.seek(0)
        file.truncate()
        file.write(" ".join(rest))
    if first == "crash":
        open("code/crash.log", "w").close()  # as programs do that leave a log when they fail
    return first == "yes"


def two_at_once(last):
    first = last + 1
    second = first + 1 if in_time() else last + 1
    return first, second
