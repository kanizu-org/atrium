# Change: areas that must not change

Some areas can't give way: a plot that has been surveyed, a road that has been handed over, the wall of a listed building. The areas around them have to fit in with them, and not the other way round.

Add `{signature}`. `LockedCover` is a new public struct with the fields `{fields}`, comparable and printable as `CleanCover` is. `locked` holds the numbers of the locked areas, in any order, and a number can be in it more than once. `cover` is what `cover_clean` gives, with these differences:

**Overlaps.** A piece that lies in one locked area goes to that one, whoever else claims it and whatever `options.overlaps` says. A piece that lies in two or more locked areas stays in all of these, and the other areas lose it. Where no locked area lies, the rule decides as before, by the same surfaces as before: those of all areas as they came in.

**Gaps.** A locked area gets no part of a gap. The gap is shared out among the other areas in the same way as before, by the sides along it that they still have after the overlaps have been given away. When none of them has a side along the gap, nobody gets it, and it stays.

**Problems.** All overlaps and gaps are listed as before, in the same order, with the same `areas`. `given_to` is empty for those that stay: pieces that lie in two or more locked areas, and gaps that nobody gets.

**The ground of a locked area.** So a locked area comes out with all pieces that it lay in, and nothing else. It is written like any other area, and like any other it has a corner at every node that its edges run through, also where only another locked area crosses it. Two locked areas may therefore still overlap in `cover`. Every other two areas fit together.

**Moved by rounding.** Pieces are made after edges have been moved to the grid's nodes, and this can shift a border of a locked area by a step. `moved` lists the locked areas to which this happened, rising: those with an edge that runs through a node which doesn't lie exactly on the straight line between the two ends of the edge. A new corner that lies exactly on that line moves nothing. An edge that an area has an even number of times isn't one of its borders, and doesn't count.

**Errors.** They are the same, in the same order. A number in `locked` that no area has is an `InvalidOption`.

With an empty `locked`, `cover` is what `cover_clean` gives. `cover_clean` and `cover_check` themselves answer as they did. The time grows as before, however many areas are locked and however many of those overlap: 40,000 areas take a few seconds at most in an optimized build.
