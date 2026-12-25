//! Minimal `serde::ser` stub so Kanizu's `geometry.rs` compiles unchanged for WKB benchmarking.

pub mod ser {
    pub trait Serialize {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>;
    }

    pub trait SerializeStruct {
        type Ok;
        type Error;
        fn serialize_field<T: Serialize + ?Sized>(
            &mut self,
            key: &'static str,
            value: &T,
        ) -> Result<(), Self::Error>;
        fn end(self) -> Result<Self::Ok, Self::Error>;
    }

    pub trait Serializer: Sized {
        type Ok;
        type Error;
        type SerializeStruct: SerializeStruct<Ok = Self::Ok, Error = Self::Error>;
        fn serialize_struct(
            self,
            name: &'static str,
            len: usize,
        ) -> Result<Self::SerializeStruct, Self::Error>;
    }

    impl Serialize for str {
        fn serialize<S: Serializer>(&self, _s: S) -> Result<S::Ok, S::Error> {
            unimplemented!("GeoJSON serialization is unused in WKB benchmarks")
        }
    }

    impl<T: Serialize + ?Sized> Serialize for &T {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            (**self).serialize(s)
        }
    }

    impl Serialize for f64 {
        fn serialize<S: Serializer>(&self, _s: S) -> Result<S::Ok, S::Error> {
            unimplemented!("GeoJSON serialization is unused in WKB benchmarks")
        }
    }

    impl<T: Serialize, const N: usize> Serialize for [T; N] {
        fn serialize<S: Serializer>(&self, _s: S) -> Result<S::Ok, S::Error> {
            unimplemented!("GeoJSON serialization is unused in WKB benchmarks")
        }
    }

    impl<T: Serialize> Serialize for [T] {
        fn serialize<S: Serializer>(&self, _s: S) -> Result<S::Ok, S::Error> {
            unimplemented!("GeoJSON serialization is unused in WKB benchmarks")
        }
    }

    impl<T: Serialize> Serialize for Vec<T> {
        fn serialize<S: Serializer>(&self, _s: S) -> Result<S::Ok, S::Error> {
            unimplemented!("GeoJSON serialization is unused in WKB benchmarks")
        }
    }
}
