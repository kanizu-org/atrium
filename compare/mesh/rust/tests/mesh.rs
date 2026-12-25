use fibrin_mesh::*;

fn grid(corners: &[(i32, i32)]) -> Vec<GridPoint> {
    corners.iter().map(|&(x, y)| GridPoint { x, y }).collect()
}

/// Twice the area of the triangle, above 0 when it turns left.
fn twice(points: &[GridPoint], t: &Triangle) -> i64 {
    let from_a = |k: usize| {
        let (a, p) = (points[t.a], points[k]);
        (i64::from(p.x) - i64::from(a.x), i64::from(p.y) - i64::from(a.y))
    };
    let ((ux, uy), (vx, vy)) = (from_a(t.b), from_a(t.c));
    ux * vy - uy * vx
}

/// Checks that each triangle turns left and that they add up to the right area.
fn check(points: &[GridPoint], ends: &[usize], count: usize, twice_area: i64) {
    let triangles = triangulate(points, ends).unwrap();
    assert_eq!(triangles.len(), count);
    assert!(triangles.iter().all(|t| twice(points, t) > 0));
    assert_eq!(triangles.iter().map(|t| twice(points, t)).sum::<i64>(), twice_area);
}

#[test]
fn a_triangle_stays_as_it_is_turned_left() {
    check(&grid(&[(0, 0), (0, 3), (4, 0)]), &[3], 1, 12);
}

#[test]
fn an_l_shaped_floor() {
    check(&grid(&[(0, 0), (20, 0), (20, 10), (10, 10), (10, 30), (0, 30)]), &[6], 4, 800);
}

#[test]
fn a_hole_stays_open_whichever_way_it_turns() {
    let mut points = grid(&[(0, 0), (10, 0), (10, 10), (0, 10), (4, 4), (6, 4), (6, 6), (4, 6)]);
    check(&points, &[4, 8], 8, 192);
    points[4..].reverse();
    check(&points, &[4, 8], 8, 192);
    points.reverse();
    assert_eq!(triangulate(&points, &[4, 8]), Err(MeshError::HoleOutside));
}

#[test]
fn the_shorter_way_across_a_kite() {
    let kite = grid(&[(0, 0), (50, -2), (100, 0), (50, 2)]);
    let joined = |a, b| {
        let has = |t: &Triangle, k| t.a == k || t.b == k || t.c == k;
        triangulate(&kite, &[4]).unwrap().iter().any(|t| has(t, a) && has(t, b))
    };
    assert!(joined(1, 3) && !joined(0, 2));
}

#[test]
fn a_square_on_the_far_ends_of_the_grid() {
    const FAR: i32 = MAX_GRID;
    check(&grid(&[(-FAR, -FAR), (FAR, -FAR), (FAR, FAR), (-FAR, FAR)]), &[4], 2, 2_000_000_000_000_000_000);
}

#[test]
fn what_is_wrong() {
    let error = |corners: &[(i32, i32)], ends: &[usize]| triangulate(&grid(corners), ends).unwrap_err();
    let square = [(0, 0), (10, 0), (10, 10), (0, 10)];
    assert_eq!(error(&square, &[]), MeshError::BadRings);
    assert_eq!(error(&square, &[3]), MeshError::BadRings);
    assert_eq!(error(&[(0, 0), (MAX_GRID + 1, 0), (0, 5)], &[3]), MeshError::CoordinateOutOfRange);
    assert_eq!(error(&[(0, 0), (5, 0), (5, 5), (0, 0)], &[4]), MeshError::DuplicatePoint);
    assert_eq!(error(&[(0, 0), (10, 10), (10, 0), (0, 10)], &[4]), MeshError::CrossingEdges);
}
