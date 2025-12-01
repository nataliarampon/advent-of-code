from collections import defaultdict
from common.util import readFile, move, Direction, isOutOfBounds

def floodFill(matrix, node, element, visited):
    area, perimeter = 0, 0
    if not isOutOfBounds(node[0], node[1], matrix): 
        if matrix[node[0]][node[1]] == element:
            perimeter -= 1
            if not visited[node]:
                visited[node] = True
                area += 1
                for direction in Direction:
                    directionArea, directionPerimeter = floodFill(matrix, move(node[0], node[1], direction.value), element, visited)
                    area += directionArea
                    perimeter += directionPerimeter
    return area, perimeter + 1

def partOneDay12(filePath):
    lines = readFile(filePath)
    visited = defaultdict(bool)
    price = 0
    for i in range(len(lines)):
        for j in range(len(lines[0])):
            if (i,j) not in visited:
                area, perimeter = floodFill(lines, (i,j), lines[i][j], visited)
                price += area * perimeter
    return price

def partTwoDay12(filePath):
    lines = readFile(filePath)
    return 0