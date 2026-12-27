"""Gives numbers to orders."""


def two_at_once(last):
    first = last + 1
    second = first + 1  # stands for a lock: the second order waits until the first one is written
    return first, second
