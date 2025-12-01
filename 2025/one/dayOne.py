from common.util import readFile

DIAL_NUMBERS = 100
DIAL_START = 50
LEFT = 'L'
RIGHT = 'R'

def partOneDay01(filePath):
    position = DIAL_START
    password = 0

    movements = readFile(filePath)
    for move in movements:
        direction, size = move[0], int(move[1:])
        position = (position + (size if direction == RIGHT else - size)) % DIAL_NUMBERS
        if position == 0:
            password += 1
    return password