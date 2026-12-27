import sys


def refund(paid, percent):
    return paid * min(max(percent, 0), 100) // 100


for line in sys.stdin:
    print(refund(*map(int, line.split())))
