# Questions

Answer from the code alone. Every answer is one number or one word. `cover_clean` is meant where nothing else is said, and areas are counted from 0.

1. Area 0 is the square (0, 0), (10, 0), (10, 10), (0, 10). Area 1 is one ring with the corners (5, -3), (5, 13), (5, 5). How many corners has area 0 in what comes out?
2. The only area is the triangle (0, 0), (4, 0), (0, 3). Arrow 2 of its net runs along one side. Which number has the arrow that follows it around the face on its left?
3. Area 0 is the triangle (0, 6), (6, 0), (9, 9). Area 1 has four rings, and each of them is one place three times: (2, 3), (4, 3), (3, 2) and (3, 4). In what comes out, area 0 has some corners between (0, 6) and (6, 0). What is the sum of their `x`? Write 0 if there are none.
4. In a sweep, one line runs from (0, 0) to (11, 5) and another one from (0, 1) to (11, 1). There are no others, and there is a stop at every whole `x`. At which `x` is the sweep when the two change places?
5. An area has two rings: (0, 0), (9, 0), (9, 9), (0, 9) and (0, 0), (6, 2), (2, 6). What is the `x` of the second corner in `points` that come out?
6. Area 0 is the square (0, 0), (10, 0), (10, 10), (0, 10) with the hole (2, 2), (8, 2), (8, 8), (2, 8). Area 1 is the square (4, 4), (6, 4), (6, 6), (4, 6). `max_gap` is 6. What is the `double_area` of the first problem?
7. A gap is the box from (0, 0) to (100, 2). Area 0 lies along all of its lower side. Along its upper side lie area 1 from `x` 0 to 40 and area 2 from there to 100. Area 3 lies along its left end and area 4 along its right end. Nothing overlaps, and `max_gap` is 5. How many areas get a part of it?
8. Two problems have the same `at` and the same `double_area`. One is an overlap of the areas 0, 1 and 2, and the other a gap beside the areas 0 and 1. Of which kind is the one that is listed first? Write `Overlap` or `Gap`.
9. A gap is the triangle (0, 0), (6, 0), (0, 8). Along its side of length 6 lies area 0, and along its side of length 8 area 3. Beyond its longest side lies a piece that is inside of the areas 1 and 2, and area 2 has the larger surface of these two. The rule is `Largest`, and `max_gap` is 10. Which area gets the gap?
10. How many areas does the problem for the gap of question 9 name in `areas`?
