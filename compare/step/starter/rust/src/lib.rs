//! Reads STEP files (ISO 10303-21, clear text encoding), the text format of IFC.

/// How deep lists and typed values may be nested. The parameter list of a record is the first
/// level.
pub const MAX_DEPTH: usize = 64;

/// One value in a STEP record.
#[derive(Debug, Clone, PartialEq)]
pub enum StepValue {
    /// `$`: left out.
    Null,
    /// `*`: worked out from other values.
    Derived,
    /// `#12`: the number of another record.
    Ref(u64),
    /// `42`
    Integer(i64),
    /// `4.2E1`
    Real(f64),
    /// `'text'`, decoded.
    Text(String),
    /// `.STANDARD.`, without the dots.
    Enum(String),
    /// `"0AF"`, without the quotes.
    Binary(String),
    /// `(1.,2.)`
    List(Vec<StepValue>),
    /// `IFCLABEL('x')`
    Typed { name: String, value: Box<StepValue> },
}

/// A name and its values, such as `IFCDIRECTION((0.,0.,1.))`.
#[derive(Debug, Clone, PartialEq)]
pub struct StepRecord {
    pub name: String,
    pub values: Vec<StepValue>,
}

/// A numbered record. It has several `records` only when the file gives several side by side
/// inside one pair of brackets.
#[derive(Debug, Clone, PartialEq)]
pub struct StepEntity {
    pub id: u64,
    pub records: Vec<StepRecord>,
}

/// A whole STEP file.
#[derive(Debug, Clone, PartialEq)]
pub struct StepFile {
    pub header: Vec<StepRecord>,
    /// The numbered records of all data sections, in file order.
    pub entities: Vec<StepEntity>,
}

/// What is wrong with a STEP file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepErrorKind {
    /// The input ends too soon.
    UnexpectedEnd,
    /// A byte that can't come next.
    UnexpectedCharacter,
    /// An integer, real or record number that is too large.
    InvalidNumber,
    /// A bad escape, a character that doesn't exist, or bytes that aren't UTF-8 inside text.
    InvalidText,
    /// A record number that was already used.
    DuplicateId,
    /// Lists and typed values nested more than `MAX_DEPTH` deep.
    TooDeep,
}

/// What is wrong with a STEP file, and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepError {
    pub kind: StepErrorKind,
    /// Position of the byte, counted from 0.
    pub at: usize,
}

impl std::fmt::Display for StepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} at byte {}", self.kind, self.at)
    }
}

impl std::error::Error for StepError {}

/// Reads a STEP file. See SPEC.md.
pub fn read_step(_bytes: &[u8]) -> Result<StepFile, StepError> {
    // Not written yet. `StepFile` may get private fields.
    Err(StepError { kind: StepErrorKind::UnexpectedEnd, at: 0 })
}

impl StepFile {
    /// The entity with this number.
    pub fn find(&self, _id: u64) -> Option<&StepEntity> {
        None
    }

    /// Numbers of the entities where any record has exactly this name, in file order.
    pub fn ids_of_type(&self, _name: &str) -> Vec<u64> {
        Vec::new()
    }

    /// Every number that a value of an entity refers to but no entity has. Rising, each once.
    pub fn missing_refs(&self) -> Vec<u64> {
        Vec::new()
    }
}
