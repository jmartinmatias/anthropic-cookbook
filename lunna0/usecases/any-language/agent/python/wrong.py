import sys


def refund(paid, percent):
    return int(paid * (min(max(percent, 0), 100) / 100))  # 100 * 0.57 is 56.99999999999999


for line in sys.stdin:
    print(refund(*map(int, line.split())))
