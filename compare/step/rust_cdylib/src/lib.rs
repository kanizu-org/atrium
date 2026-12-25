//! The plain Rust version behind a C function, to compare library sizes with Blood's.

use plasma_step::{StepValue, read_step};

/// Adds up what a file holds, so that two readers can be compared: how many values, and a sum
/// of their numbers, bits and lengths.
fn tally(values: &[StepValue], count: &mut u64, sum: &mut u64) {
    for value in values {
        *count += 1;
        let part = match value {
            StepValue::Null => 1,
            StepValue::Derived => 2,
            StepValue::Ref(id) => *id,
            StepValue::Integer(n) => *n as u64,
            StepValue::Real(x) => x.to_bits(),
            StepValue::Text(text) => text.len() as u64,
            StepValue::Enum(name) => name.len() as u64,
            StepValue::Binary(digits) => digits.len() as u64,
            StepValue::List(items) => {
                tally(items, count, sum);
                0
            }
            StepValue::Typed { value, .. } => {
                tally(std::slice::from_ref(value), count, sum);
                0
            }
        };
        *sum = sum.wrapping_add(part);
    }
}

/// How many values the entities of a STEP file hold, and a sum over them.
pub fn read_and_tally(bytes: &[u8]) -> Option<(u64, u64)> {
    let file = read_step(bytes).ok()?;
    let (mut count, mut sum) = (0, 0);
    for record in file.entities.iter().flat_map(|entity| &entity.records) {
        tally(&record.values, &mut count, &mut sum);
    }
    Some((count, sum))
}

/// # Safety
/// `bytes` must be valid for `len` bytes, and `out_count` and `out_sum` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_step_read(
    bytes: *const u8,
    len: usize,
    out_count: *mut u64,
    out_sum: *mut u64,
) -> i32 {
    match read_and_tally(unsafe { std::slice::from_raw_parts(bytes, len) }) {
        Some((count, sum)) => {
            unsafe {
                *out_count = count;
                *out_sum = sum;
            }
            0
        }
        None => -1,
    }
}
