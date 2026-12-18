from itertools import product

# Exact grades: 0, 1, 2 stand for 0, 1/2, 1.
TOP = 2


def compose(matrix, x):
    return tuple(max(min(a, u) for a, u in zip(row, x)) for row in matrix)


def greatest(matrix, b):
    upper = tuple(min(v if a > v else TOP for a, v in zip(col, b))
                  for col in zip(*matrix))
    return upper if compose(matrix, upper) == b else None


def check():
    count = 0
    for a in product(range(3), repeat=6):
        matrix = (a[:3], a[3:])
        for b in product(range(3), repeat=2):
            solutions = []
            for x in product(range(3), repeat=3):
                # Membership at each threshold can be checked with Boolean logic.
                if all(any(c >= t and u >= t for c, u in zip(row, x)) == (v >= t)
                       for row, v in zip(matrix, b) for t in (1, 2)):
                    solutions.append(x)
            got = greatest(matrix, b)
            if not solutions:
                assert got is None
            else:
                assert got in solutions
                assert all(all(u <= v for u, v in zip(x, got)) for x in solutions)
            count += 1
    return count


if __name__ == "__main__":
    print(f"Verified {check()} systems")
    answer = greatest(((2, 1, 0), (0, 2, 1)), (1, 2))
    print("Greatest solution (half-units):", *answer)
    assert greatest(((1, 1, 0), (0, 2, 1)), (2, 1)) is None
    print("Impossible system: no solution")
