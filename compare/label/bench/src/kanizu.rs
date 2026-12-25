//! Kanizu's own `polylabel.rs`, unchanged, with just enough around it to compile alone.
//!
//! `run.sh` fetches the file at a fixed commit. It isn't in this repository.

/// Stand-ins for the parts of Kanizu's `geometry.rs` that the file names. The benchmark calls
/// only functions that don't use them.
pub mod geometry {
    #![allow(dead_code)]

    pub enum Geometry {
        Xy(Shape<[f64; 2]>),
        Xyz(Shape<[f64; 3]>),
    }

    pub enum Shape<C> {
        Polygon(Vec<Vec<C>>),
        MultiPolygon(Vec<Vec<Vec<C>>>),
        Other,
    }

    pub fn round_half_even(_: f64, _: usize) -> f64 {
        unimplemented!("not part of the comparison")
    }
}

pub mod editing {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Mercator {
        pub x: f64,
        pub y: f64,
    }

    impl Mercator {
        pub fn from_lon_lat(_: f64, _: f64) -> Mercator {
            unimplemented!("not part of the comparison")
        }

        pub fn is_finite(self) -> bool {
            self.x.is_finite() && self.y.is_finite()
        }
    }

    pub fn lon_lat_of(_: [f64; 2]) -> [f64; 2] {
        unimplemented!("not part of the comparison")
    }

    #[allow(dead_code)]
    pub mod polylabel {
        include!(concat!(env!("OUT_DIR"), "/polylabel.rs"));
    }
}
