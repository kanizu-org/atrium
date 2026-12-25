use marrow_join::*;

fn at(x: f64, y: f64) -> Point2 {
    Point2 { x, y }
}

#[test]
fn finds_the_plot_of_each_tree() {
    // Two plots side by side, the second with a pond.
    let points = [
        at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0),
        at(10.0, 0.0), at(20.0, 0.0), at(20.0, 10.0), at(10.0, 10.0),
        at(14.0, 4.0), at(16.0, 4.0), at(16.0, 6.0), at(14.0, 6.0),
    ];
    let index = AreaIndex::build(&points, &[4, 8, 12], &[1, 3]).unwrap();
    let trees = [at(5.0, 5.0), at(12.0, 5.0), at(15.0, 5.0), at(10.0, 5.0), at(25.0, 5.0)];
    assert_eq!(index.locate(&trees, 2).unwrap(), [Some(0), Some(1), None, Some(1), None]);
    assert_eq!(index.locate(&trees, 0).unwrap_err().to_string(), "InvalidWorkers");
}

#[test]
fn searches_boxes_the_same_as_looking_at_all_of_them() {
    let mut state = 1u64;
    let mut below = |n: u64| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 33) % n) as f64
    };
    for _ in 0..8 {
        let boxes: Vec<Box2> = (0..1 + below(600) as usize)
            .map(|_| {
                let (x, y) = (below(500), below(500));
                Box2 { min_x: x, min_y: y, max_x: x + below(40), max_y: y + below(40) }
            })
            .collect();
        let index = BoxIndex::build(&boxes).unwrap();
        for w in &boxes {
            let touches = |b: &Box2| {
                b.min_x <= w.max_x && w.min_x <= b.max_x && b.min_y <= w.max_y && w.min_y <= b.max_y
            };
            let wanted: Vec<usize> = (0..boxes.len()).filter(|&i| touches(&boxes[i])).collect();
            assert_eq!(index.search(*w), wanted);
        }
    }
}
