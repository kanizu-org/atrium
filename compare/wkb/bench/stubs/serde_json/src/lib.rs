//! Minimal `serde_json` stub so Kanizu's `geometry.rs` compiles unchanged for WKB benchmarking.

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Array(Vec<Value>),
}

impl Value {
    pub fn get(&self, _key: &str) -> Option<&Value> {
        None
    }

    pub fn as_str(&self) -> Option<&str> {
        None
    }

    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        None
    }
}

pub fn to_value<T: serde::ser::Serialize + ?Sized>(_value: &T) -> Result<Value, &'static str> {
    Err("GeoJSON serialization is unused in WKB benchmarks")
}
