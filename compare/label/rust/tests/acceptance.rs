// Written by compare/label/cases.py from its table. Edit the table, not this file.

use marrow_label::{LabelError, LabelOptions, Point2, label_point};

/// Distance to the nearest edge, worked out apart from the code under test. Negative outside.
fn accept_distance(points: &[Point2], ring_ends: &[usize], p: Point2) -> f64 {
    let mut nearest = f64::INFINITY;
    let mut crossings = 0;
    let mut start = 0;
    for &end in ring_ends {
        for i in start..end {
            let a = points[i];
            let b = points[if i + 1 == end { start } else { i + 1 }];
            let len = (b.x - a.x).hypot(b.y - a.y);
            let t = if len > 0.0 { ((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / (len * len) } else { 0.0 };
            let s = t.clamp(0.0, 1.0);
            nearest = nearest.min((p.x - a.x - s * (b.x - a.x)).hypot(p.y - a.y - s * (b.y - a.y)));
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
                crossings += 1;
            }
        }
        start = end;
    }
    if crossings % 2 == 1 { nearest } else { -nearest }
}

/// `best` is the largest distance possible, known to within `slack`.
fn accept_point(points: &[Point2], ring_ends: &[usize], options: LabelOptions, best: f64, slack: f64, finishes: bool) -> bool {
    let Ok(got) = label_point(points, ring_ends, options) else { return false };
    let real = accept_distance(points, ring_ends, got.point);
    let within = got.distance >= best - options.tolerance - slack && got.gap <= options.tolerance;
    got.distance > 0.0
        && (got.distance - real).abs() <= slack
        && got.distance <= best + slack
        && got.gap >= 0.0
        && got.distance + got.gap >= best - slack
        && within == finishes
}

fn accept_error(points: &[Point2], ring_ends: &[usize], options: LabelOptions, want: LabelError) -> bool {
    label_point(points, ring_ends, options).is_err_and(|e| e == want)
}

fn points_of(xy: &[(f64, f64)]) -> Vec<Point2> {
    xy.iter().map(|&(x, y)| Point2 { x, y }).collect()
}

#[test]
fn accept_square() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 0.5, 1.0000001e-08, true));
}

#[test]
fn accept_square_with_a_repeated_closing_vertex() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
        (0.0, 0.0),
    ]);
    let ends: Vec<usize> = vec![5];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 0.5, 1.0000001e-08, true));
}

#[test]
fn accept_clockwise_square() {
    let points = points_of(&[
        (0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 0.5, 1.0000001e-08, true));
}

#[test]
fn accept_rectangle_on_negative_coordinates() {
    let points = points_of(&[
        (-30.0, -8.0), (-10.0, -8.0), (-10.0, -2.0), (-30.0, -2.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 3.0, 2.0000003e-07, true));
}

#[test]
fn accept_right_triangle() {
    let points = points_of(&[
        (0.0, 0.0), (3.0, 0.0), (0.0, 4.0),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 0.0001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 1.0, 4.0000004e-08, true));
}

#[test]
fn accept_l_shaped_room() {
    let points = points_of(&[
        (0.0, 0.0), (10.0, 0.0), (10.0, 4.0), (4.0, 4.0),
        (4.0, 10.0), (0.0, 10.0),
    ]);
    let ends: Vec<usize> = vec![6];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 2.3431457505076203, 1.0000000999999999e-07, true));
}

#[test]
fn accept_l_shaped_room_in_millimetres() {
    let points = points_of(&[
        (0.0, 0.0), (10000.0, 0.0), (10000.0, 4000.0), (4000.0, 4000.0),
        (4000.0, 10000.0), (0.0, 10000.0),
    ]);
    let ends: Vec<usize> = vec![6];
    let options = LabelOptions { tolerance: 1.0, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 2343.1457505076205, 0.00010000001, true));
}

#[test]
fn accept_l_shaped_room_at_map_coordinates() {
    let points = points_of(&[
        (501234.5, 4649776.25), (501244.5, 4649776.25), (501244.5, 4649780.25), (501238.5, 4649780.25),
        (501238.5, 4649786.25), (501234.5, 4649786.25),
    ]);
    let ends: Vec<usize> = vec![6];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 2.3431457505076203, 1.0464978624999999e-07, true));
}

#[test]
fn accept_u_shaped_floor_whose_centroid_is_in_the_gap() {
    let points = points_of(&[
        (0.0, 0.0), (30.0, 0.0), (30.0, 20.0), (22.0, 20.0),
        (22.0, 6.0), (8.0, 6.0), (8.0, 20.0), (0.0, 20.0),
    ]);
    let ends: Vec<usize> = vec![8];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 4.202041025273502, 3.0000003e-07, true));
}

#[test]
fn accept_square_with_a_square_courtyard() {
    let points = points_of(&[
        (0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0),
        (4.0, 4.0), (6.0, 4.0), (6.0, 6.0), (4.0, 6.0),
    ]);
    let ends: Vec<usize> = vec![4, 8];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 2.3431457486003637, 1.0000000999999999e-07, true));
}

#[test]
fn accept_courtyard_off_to_one_side() {
    let points = points_of(&[
        (0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0),
        (1.0, 2.0), (7.0, 2.0), (7.0, 8.0), (1.0, 8.0),
    ]);
    let ends: Vec<usize> = vec![4, 8];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 5.0, 2.0000001999999998e-07, true));
}

#[test]
fn accept_hall_with_six_columns() {
    let points = points_of(&[
        (0.0, 0.0), (24.0, 0.0), (24.0, 16.0), (0.0, 16.0),
        (5.6, 4.6), (6.4, 4.6), (6.4, 5.4), (5.6, 5.4),
        (5.6, 10.6), (6.4, 10.6), (6.4, 11.4), (5.6, 11.4),
        (11.6, 4.6), (12.4, 4.6), (12.4, 5.4), (11.6, 5.4),
        (11.6, 10.6), (12.4, 10.6), (12.4, 11.4), (11.6, 11.4),
        (17.6, 4.6), (18.4, 4.6), (18.4, 5.4), (17.6, 5.4),
        (17.6, 10.6), (18.4, 10.6), (18.4, 11.4), (17.6, 11.4),
    ]);
    let ends: Vec<usize> = vec![4, 8, 12, 16, 20, 24, 28];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 3.6769552463649795, 2.40000024e-07, true));
}

#[test]
fn accept_frame_with_one_thick_wall_almost_square() {
    let points = points_of(&[
        (0.0, 0.0), (10.1, 0.0), (10.1, 10.0), (0.0, 10.0),
        (0.1, 0.1), (10.0, 0.1), (10.0, 9.0), (0.1, 9.0),
    ]);
    let ends: Vec<usize> = vec![4, 8];
    let options = LabelOptions { tolerance: 0.05, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 0.5, 1.0100001010000001e-07, true));
}

#[test]
fn accept_ring_corridor_wider_on_one_side() {
    let points = points_of(&[
        (0.0, 0.0), (25.0, 0.0), (25.0, 10.0), (0.0, 10.0),
        (1.0, 3.0), (24.0, 3.0), (24.0, 9.0), (1.0, 9.0),
    ]);
    let ends: Vec<usize> = vec![4, 8];
    let options = LabelOptions { tolerance: 0.05, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 1.5, 2.5000002499999997e-07, true));
}

#[test]
fn accept_corridor_with_a_room_at_the_end() {
    let points = points_of(&[
        (0.0, 0.0), (20.0, 0.0), (20.0, 5.0), (15.0, 5.0),
        (15.0, 2.0), (0.0, 2.0),
    ]);
    let ends: Vec<usize> = vec![6];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 2.5, 2.0000001999999998e-07, true));
}

#[test]
fn accept_long_corridor() {
    let points = points_of(&[
        (0.0, 0.0), (100.0, 0.0), (100.0, 2.0), (0.0, 2.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 1.0, 1.0000000999999999e-06, true));
}

#[test]
fn accept_corridor_longer_than_64_squares_up_the_y_axis() {
    let points = points_of(&[
        (0.0, 0.0), (2.0, 0.0), (2.0, 1000.0), (0.0, 1000.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 0.1, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 1.0, 1.0000001e-05, true));
}

#[test]
fn accept_triangle_at_the_largest_coordinates_found_from_its_centroid() {
    let points = points_of(&[
        (-1.0e+100, -1.0e+100), (1.0e+100, -1.0e+100), (-1.0e+100, 1.0e+100),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 1.0e+102, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 5.857864376269049e+99, 2.0000001e+92, true));
}

#[test]
fn accept_tiny_square() {
    let points = points_of(&[
        (0.0, 0.0), (1.0e-06, 0.0), (1.0e-06, 1.0e-06), (0.0, 1.0e-06),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 1.0e-09, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 5.0e-07, 1.0000001e-14, true));
}

#[test]
fn accept_circle_of_100_sides() {
    let points = points_of(&[
        (50.0, 0.0), (49.901336421413575, 3.1395259764656687), (49.60573506572389, 6.266661678215213), (49.114362536434435, 9.36906572928623),
        (48.429158056431554, 12.43449435824274), (47.552825814757675, 15.450849718747369), (46.488824294412574, 18.406227634233897), (45.241352623300976, 21.288964578253633),
        (43.81533400219318, 24.087683705085766), (42.216396275100756, 26.791339748949834), (40.45084971874737, 29.389262614623657), (38.525662138789464, 31.87119948743448),
        (36.448431371070576, 34.22735529643443), (34.22735529643443, 36.448431371070576), (31.871199487434488, 38.525662138789464), (29.38926261462366, 40.450849718747364),
        (26.791339748949827, 42.216396275100756), (24.08768370508576, 43.81533400219318), (21.288964578253633, 45.241352623300976), (18.406227634233904, 46.48882429441257),
        (15.450849718747373, 47.552825814757675), (12.434494358242738, 48.429158056431554), (9.369065729286238, 49.11436253643443), (6.266661678215224, 49.60573506572389),
        (3.139525976465676, 49.901336421413575), (3.061616997868383e-15, 50.0), (-3.13952597646567, 49.901336421413575), (-6.266661678215208, 49.60573506572389),
        (-9.36906572928623, 49.114362536434435), (-12.434494358242743, 48.429158056431554), (-15.450849718747357, 47.55282581475768), (-18.406227634233886, 46.488824294412574),
        (-21.288964578253637, 45.241352623300976), (-24.087683705085773, 43.815334002193175), (-26.791339748949845, 42.21639627510075), (-29.38926261462365, 40.45084971874737),
        (-31.871199487434488, 38.525662138789464), (-34.22735529643444, 36.44843137107057), (-36.44843137107057, 34.22735529643444), (-38.52566213878946, 31.87119948743449),
        (-40.450849718747364, 29.38926261462366), (-42.21639627510074, 26.79133974894985), (-43.81533400219318, 24.08768370508576), (-45.24135262330097, 21.288964578253644),
        (-46.48882429441257, 18.406227634233908), (-47.552825814757675, 15.450849718747376), (-48.42915805643155, 12.434494358242763), (-49.114362536434435, 9.369065729286229),
        (-49.60573506572389, 6.266661678215227), (-49.901336421413575, 3.139525976465679), (-50.0, 6.123233995736766e-15), (-49.901336421413575, -3.1395259764656673),
        (-49.60573506572389, -6.266661678215215), (-49.11436253643443, -9.369065729286238), (-48.42915805643156, -12.434494358242729), (-47.55282581475768, -15.450849718747364),
        (-46.488824294412574, -18.406227634233897), (-45.24135262330098, -21.288964578253612), (-43.815334002193175, -24.08768370508577), (-42.216396275100756, -26.79133974894982),
        (-40.45084971874739, -29.389262614623636), (-38.525662138789464, -31.87119948743448), (-36.44843137107059, -34.22735529643442), (-34.22735529643443, -36.448431371070576),
        (-31.871199487434478, -38.52566213878947), (-29.38926261462366, -40.450849718747364), (-26.791339748949817, -42.21639627510076), (-24.087683705085762, -43.81533400219318),
        (-21.28896457825361, -45.24135262330099), (-18.40622763423389, -46.488824294412574), (-15.450849718747378, -47.552825814757675), (-12.434494358242722, -48.42915805643156),
        (-9.369065729286232, -49.114362536434435), (-6.26666167821523, -49.60573506572389), (-3.1395259764656602, -49.901336421413575), (-9.184850993605149e-15, -50.0),
        (3.1395259764656416, -49.901336421413575), (6.266661678215211, -49.60573506572389), (9.369065729286213, -49.114362536434435), (12.434494358242747, -48.429158056431554),
        (15.450849718747362, -47.55282581475768), (18.406227634233872, -46.48882429441258), (21.28896457825359, -45.241352623301), (24.087683705085787, -43.81533400219317),
        (26.791339748949838, -42.21639627510075), (29.389262614623647, -40.45084971874738), (31.871199487434467, -38.52566213878948), (34.227355296434396, -36.448431371070605),
        (36.44843137107056, -34.227355296434446), (38.52566213878947, -31.87119948743448), (40.450849718747364, -29.389262614623668), (42.216396275100735, -26.791339748949856),
        (43.815334002193154, -24.087683705085805), (45.24135262330097, -21.28896457825365), (46.488824294412574, -18.406227634233893), (47.552825814757675, -15.450849718747381),
        (48.42915805643155, -12.434494358242768), (49.114362536434435, -9.369065729286234), (49.60573506572389, -6.2666616782152325), (49.901336421413575, -3.1395259764656633),
    ]);
    let ends: Vec<usize> = vec![100];
    let options = LabelOptions { tolerance: 0.001, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 49.97532801828658, 1.00000005e-06, true));
}

#[test]
fn accept_rough_coastline_of_200_points() {
    let points = points_of(&[
        (72.953, 0.0), (66.001, 2.074), (85.868, 5.402), (62.618, 5.919),
        (80.793, 10.207), (73.709, 11.674), (61.216, 11.678), (78.364, 17.516),
        (59.568, 15.294), (74.275, 21.579), (59.721, 19.404), (59.867, 21.553),
        (71.575, 28.339), (85.419, 36.964), (58.77, 27.655), (61.417, 31.293),
        (74.571, 40.996), (84.274, 49.839), (70.15, 44.519), (62.748, 42.644),
        (80.133, 58.22), (48.882, 37.916), (72.689, 60.134), (53.696, 47.34),
        (47.944, 45.023), (45.758, 45.758), (49.52, 52.733), (61.267, 69.494),
        (42.853, 51.801), (51.033, 65.791), (50.289, 69.217), (42.098, 61.945),
        (43.889, 69.159), (31.821, 53.806), (30.054, 54.668), (30.98, 60.801),
        (37.135, 78.915), (30.622, 70.762), (26.713, 67.47), (28.258, 78.491),
        (24.143, 74.304), (20.085, 69.132), (22.824, 88.892), (19.188, 85.841),
        (13.072, 68.528), (12.98, 81.955), (10.153, 80.369), (8.941, 94.584),
        (5.6, 89.002), (2.246, 71.482), (0.0, 99.207), (-2.033, 64.691),
        (-4.818, 76.574), (-8.497, 89.885), (-8.282, 65.558), (-12.446, 78.579),
        (-11.537, 60.478), (-18.919, 84.64), (-22.527, 87.737), (-23.134, 79.629),
        (-29.363, 90.369), (-24.575, 68.261), (-32.326, 81.645), (-33.271, 76.885),
        (-35.423, 75.278), (-35.524, 69.72), (-45.092, 82.021), (-49.778, 84.17),
        (-42.311, 66.671), (-48.657, 71.597), (-36.694, 50.504), (-53.972, 69.581),
        (-54.745, 66.176), (-65.949, 74.804), (-63.579, 67.704), (-50.476, 50.476),
        (-54.987, 51.637), (-65.069, 57.366), (-46.926, 38.821), (-62.002, 48.093),
        (-53.979, 39.218), (-53.499, 36.358), (-52.651, 33.413), (-78.095, 46.185),
        (-57.112, 31.398), (-62.285, 31.736), (-68.439, 32.205), (-87.055, 37.672),
        (-58.783, 23.274), (-73.358, 26.411), (-77.965, 25.332), (-91.55, 26.598),
        (-89.857, 23.071), (-92.282, 20.627), (-69.877, 13.33), (-75.669, 11.985),
        (-73.765, 9.319), (-94.944, 8.975), (-98.115, 6.173), (-66.004, 2.074),
        (-67.049, 0.0), (-69.244, -2.176), (-69.197, -4.353), (-79.046, -7.472),
        (-82.906, -10.473), (-69.642, -11.03), (-59.098, -11.274), (-74.909, -16.744),
        (-72.421, -18.595), (-79.372, -23.06), (-93.321, -30.322), (-82.44, -29.68),
        (-74.958, -29.678), (-77.737, -33.64), (-78.763, -37.063), (-55.385, -28.22),
        (-84.109, -46.239), (-78.499, -46.424), (-80.195, -50.893), (-76.021, -51.664),
        (-61.239, -44.492), (-60.02, -46.556), (-49.422, -40.885), (-64.038, -56.457),
        (-45.553, -42.777), (-44.331, -44.331), (-46.789, -49.825), (-43.972, -49.876),
        (-46.916, -56.711), (-38.063, -49.071), (-35.273, -48.549), (-37.126, -54.629),
        (-34.324, -54.086), (-37.946, -64.163), (-29.397, -53.472), (-43.117, -84.622),
        (-36.005, -76.515), (-26.189, -60.519), (-25.802, -65.168), (-25.031, -69.527),
        (-23.042, -70.917), (-18.11, -62.336), (-23.366, -91.006), (-21.754, -97.322),
        (-14.736, -77.247), (-12.414, -78.376), (-7.951, -62.935), (-6.031, -63.803),
        (-4.628, -73.56), (-2.217, -70.555), (-0.0, -93.154), (2.087, -66.425),
        (3.825, -60.804), (9.226, -97.604), (10.168, -80.491), (10.303, -65.053),
        (15.314, -80.279), (13.325, -59.611), (20.175, -78.576), (27.659, -95.204),
        (29.212, -89.906), (29.757, -82.654), (25.932, -65.498), (29.654, -68.527),
        (28.392, -60.335), (41.258, -80.972), (39.168, -71.247), (46.405, -78.467),
        (39.215, -61.793), (38.74, -57.004), (54.347, -74.802), (60.921, -78.539),
        (59.985, -72.509), (61.001, -69.193), (63.48, -67.6), (63.353, -63.353),
        (50.35, -47.281), (60.538, -53.372), (57.189, -47.311), (48.325, -37.485),
        (49.445, -35.924), (58.869, -40.007), (59.413, -37.705), (75.488, -44.643),
        (86.106, -47.337), (69.4, -35.361), (88.203, -41.505), (91.336, -39.525),
        (91.304, -36.15), (70.176, -25.265), (65.45, -21.266), (66.331, -19.271),
        (65.736, -16.878), (66.533, -14.872), (83.458, -15.92), (94.83, -15.02),
        (92.879, -11.733), (78.828, -7.451), (85.949, -5.407), (91.94, -2.889),
    ]);
    let ends: Vec<usize> = vec![200];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 60.81905465674498, 1.9681100992069998e-06, true));
}

#[test]
fn accept_spiky_star_of_60_points() {
    let points = points_of(&[
        (50.714, 0.0), (60.049, 6.311), (91.143, 19.373), (49.368, 16.041),
        (50.89, 22.658), (54.442, 31.432), (21.536, 15.647), (41.669, 37.519),
        (44.624, 49.56), (47.827, 65.828), (9.236, 15.996), (15.174, 34.081),
        (5.612, 17.272), (17.229, 81.057), (7.569, 72.013), (0.0, 13.769),
        (-10.285, 97.858), (-20.132, 94.712), (-21.277, 65.483), (-26.601, 59.746),
        (-12.087, 20.936), (-6.671, 9.182), (-38.511, 42.771), (-11.414, 10.278),
        (-21.94, 15.94), (-27.518, 15.887), (-11.609, 5.169), (-49.221, 15.993),
        (-48.563, 10.322), (-85.348, 8.97), (-56.721, 0.0), (-67.256, -7.069),
        (-53.778, -11.431), (-66.213, -21.514), (-46.737, -20.809), (-30.341, -17.517),
        (-80.731, -58.655), (-74.026, -66.654), (-57.291, -63.628), (-43.321, -59.627),
        (-19.187, -33.234), (-12.475, -28.018), (-11.129, -34.251), (-3.393, -15.963),
        (-8.254, -78.533), (-0.0, -46.036), (9.01, -85.72), (9.312, -43.808),
        (29.735, -91.514), (35.084, -78.8), (5.025, -8.703), (16.972, -23.36),
        (61.509, -68.313), (38.866, -34.995), (79.472, -57.74), (39.636, -22.884),
        (15.141, -6.741), (63.389, -20.596), (78.316, -16.647), (34.092, -3.583),
    ]);
    let ends: Vec<usize> = vec![60];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_point(&points, &ends, options, 15.942928385682666, 1.893720097858e-06, true));
}

#[test]
fn accept_stopped_early_with_a_point_in_hand() {
    let points = points_of(&[
        (72.953, 0.0), (66.001, 2.074), (85.868, 5.402), (62.618, 5.919),
        (80.793, 10.207), (73.709, 11.674), (61.216, 11.678), (78.364, 17.516),
        (59.568, 15.294), (74.275, 21.579), (59.721, 19.404), (59.867, 21.553),
        (71.575, 28.339), (85.419, 36.964), (58.77, 27.655), (61.417, 31.293),
        (74.571, 40.996), (84.274, 49.839), (70.15, 44.519), (62.748, 42.644),
        (80.133, 58.22), (48.882, 37.916), (72.689, 60.134), (53.696, 47.34),
        (47.944, 45.023), (45.758, 45.758), (49.52, 52.733), (61.267, 69.494),
        (42.853, 51.801), (51.033, 65.791), (50.289, 69.217), (42.098, 61.945),
        (43.889, 69.159), (31.821, 53.806), (30.054, 54.668), (30.98, 60.801),
        (37.135, 78.915), (30.622, 70.762), (26.713, 67.47), (28.258, 78.491),
        (24.143, 74.304), (20.085, 69.132), (22.824, 88.892), (19.188, 85.841),
        (13.072, 68.528), (12.98, 81.955), (10.153, 80.369), (8.941, 94.584),
        (5.6, 89.002), (2.246, 71.482), (0.0, 99.207), (-2.033, 64.691),
        (-4.818, 76.574), (-8.497, 89.885), (-8.282, 65.558), (-12.446, 78.579),
        (-11.537, 60.478), (-18.919, 84.64), (-22.527, 87.737), (-23.134, 79.629),
        (-29.363, 90.369), (-24.575, 68.261), (-32.326, 81.645), (-33.271, 76.885),
        (-35.423, 75.278), (-35.524, 69.72), (-45.092, 82.021), (-49.778, 84.17),
        (-42.311, 66.671), (-48.657, 71.597), (-36.694, 50.504), (-53.972, 69.581),
        (-54.745, 66.176), (-65.949, 74.804), (-63.579, 67.704), (-50.476, 50.476),
        (-54.987, 51.637), (-65.069, 57.366), (-46.926, 38.821), (-62.002, 48.093),
        (-53.979, 39.218), (-53.499, 36.358), (-52.651, 33.413), (-78.095, 46.185),
        (-57.112, 31.398), (-62.285, 31.736), (-68.439, 32.205), (-87.055, 37.672),
        (-58.783, 23.274), (-73.358, 26.411), (-77.965, 25.332), (-91.55, 26.598),
        (-89.857, 23.071), (-92.282, 20.627), (-69.877, 13.33), (-75.669, 11.985),
        (-73.765, 9.319), (-94.944, 8.975), (-98.115, 6.173), (-66.004, 2.074),
        (-67.049, 0.0), (-69.244, -2.176), (-69.197, -4.353), (-79.046, -7.472),
        (-82.906, -10.473), (-69.642, -11.03), (-59.098, -11.274), (-74.909, -16.744),
        (-72.421, -18.595), (-79.372, -23.06), (-93.321, -30.322), (-82.44, -29.68),
        (-74.958, -29.678), (-77.737, -33.64), (-78.763, -37.063), (-55.385, -28.22),
        (-84.109, -46.239), (-78.499, -46.424), (-80.195, -50.893), (-76.021, -51.664),
        (-61.239, -44.492), (-60.02, -46.556), (-49.422, -40.885), (-64.038, -56.457),
        (-45.553, -42.777), (-44.331, -44.331), (-46.789, -49.825), (-43.972, -49.876),
        (-46.916, -56.711), (-38.063, -49.071), (-35.273, -48.549), (-37.126, -54.629),
        (-34.324, -54.086), (-37.946, -64.163), (-29.397, -53.472), (-43.117, -84.622),
        (-36.005, -76.515), (-26.189, -60.519), (-25.802, -65.168), (-25.031, -69.527),
        (-23.042, -70.917), (-18.11, -62.336), (-23.366, -91.006), (-21.754, -97.322),
        (-14.736, -77.247), (-12.414, -78.376), (-7.951, -62.935), (-6.031, -63.803),
        (-4.628, -73.56), (-2.217, -70.555), (-0.0, -93.154), (2.087, -66.425),
        (3.825, -60.804), (9.226, -97.604), (10.168, -80.491), (10.303, -65.053),
        (15.314, -80.279), (13.325, -59.611), (20.175, -78.576), (27.659, -95.204),
        (29.212, -89.906), (29.757, -82.654), (25.932, -65.498), (29.654, -68.527),
        (28.392, -60.335), (41.258, -80.972), (39.168, -71.247), (46.405, -78.467),
        (39.215, -61.793), (38.74, -57.004), (54.347, -74.802), (60.921, -78.539),
        (59.985, -72.509), (61.001, -69.193), (63.48, -67.6), (63.353, -63.353),
        (50.35, -47.281), (60.538, -53.372), (57.189, -47.311), (48.325, -37.485),
        (49.445, -35.924), (58.869, -40.007), (59.413, -37.705), (75.488, -44.643),
        (86.106, -47.337), (69.4, -35.361), (88.203, -41.505), (91.336, -39.525),
        (91.304, -36.15), (70.176, -25.265), (65.45, -21.266), (66.331, -19.271),
        (65.736, -16.878), (66.533, -14.872), (83.458, -15.92), (94.83, -15.02),
        (92.879, -11.733), (78.828, -7.451), (85.949, -5.407), (91.94, -2.889),
    ]);
    let ends: Vec<usize> = vec![200];
    let options = LabelOptions { tolerance: 1.0e-09, max_cells: 100 };
    assert!(accept_point(&points, &ends, options, 60.81905465674498, 1.9681100992069998e-06, false));
}

#[test]
fn accept_tolerance_zero() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 0.0, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::InvalidOptions));
}

#[test]
fn accept_tolerance_nan() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: f64::NAN, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::InvalidOptions));
}

#[test]
fn accept_tolerance_infinite() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: f64::INFINITY, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::InvalidOptions));
}

#[test]
fn accept_max_cells_below_100() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 0.01, max_cells: 99 };
    assert!(accept_error(&points, &ends, options, LabelError::InvalidOptions));
}

#[test]
fn accept_options_are_checked_before_rings() {
    let points = points_of(&[
    ]);
    let ends: Vec<usize> = vec![];
    let options = LabelOptions { tolerance: -1.0, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::InvalidOptions));
}

#[test]
fn accept_no_rings() {
    let points = points_of(&[
    ]);
    let ends: Vec<usize> = vec![];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::BadRings));
}

#[test]
fn accept_ring_ends_that_do_not_rise() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![4, 4];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::BadRings));
}

#[test]
fn accept_ring_end_past_the_points() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![5];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::BadRings));
}

#[test]
fn accept_points_after_the_last_ring() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::BadRings));
}

#[test]
fn accept_ring_of_two_points() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![2];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::BadRings));
}

#[test]
fn accept_closed_ring_of_two_points() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 1.0), (0.0, 0.0),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::BadRings));
}

#[test]
fn accept_hole_of_two_points() {
    let points = points_of(&[
        (0.0, 0.0), (9.0, 0.0), (9.0, 9.0), (0.0, 9.0),
        (1.0, 1.0), (2.0, 2.0),
    ]);
    let ends: Vec<usize> = vec![4, 6];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::BadRings));
}

#[test]
fn accept_coordinate_nan() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, f64::NAN), (1.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::InvalidCoordinate));
}

#[test]
fn accept_coordinate_infinite() {
    let points = points_of(&[
        (0.0, 0.0), (f64::INFINITY, 0.0), (1.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::InvalidCoordinate));
}

#[test]
fn accept_coordinate_too_large() {
    let points = points_of(&[
        (0.0, 0.0), (1.0e+151, 0.0), (1.0, 1.0),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::InvalidCoordinate));
}

#[test]
fn accept_rings_are_checked_before_coordinates() {
    let points = points_of(&[
        (0.0, 0.0), (f64::NAN, 0.0),
    ]);
    let ends: Vec<usize> = vec![2];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::BadRings));
}

#[test]
fn accept_all_points_in_one_place() {
    let points = points_of(&[
        (5.0, 5.0), (5.0, 5.0), (5.0, 5.0), (5.0, 5.0),
    ]);
    let ends: Vec<usize> = vec![4];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::NoInterior));
}

#[test]
fn accept_points_on_a_slanted_line() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 1.0), (2.0, 2.0),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::NoInterior));
}

#[test]
fn accept_points_on_a_level_line() {
    let points = points_of(&[
        (0.0, 0.0), (1.0, 0.0), (2.0, 0.0),
    ]);
    let ends: Vec<usize> = vec![3];
    let options = LabelOptions { tolerance: 0.01, max_cells: 100000 };
    assert!(accept_error(&points, &ends, options, LabelError::NoInterior));
}

#[test]
fn accept_sliver_too_thin_to_hit_in_100_cells() {
    let points = points_of(&[
        (0.0, 0.0), (1000.0, 0.0), (1000.0, 1.0e-06), (1.0e-06, 1.0e-06),
        (1.0e-06, 1000.0), (0.0, 1000.0),
    ]);
    let ends: Vec<usize> = vec![6];
    let options = LabelOptions { tolerance: 1.0e-07, max_cells: 100 };
    assert!(accept_error(&points, &ends, options, LabelError::SearchLimit));
}
