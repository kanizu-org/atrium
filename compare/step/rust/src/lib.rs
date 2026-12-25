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

/// A whole STEP file. Two are equal when they hold the same, wherever it stands in the text.
#[derive(Debug, Clone)]
pub struct StepFile {
    pub header: Vec<StepRecord>,
    /// The numbered records of all data sections, in file order.
    pub entities: Vec<StepEntity>,
    index: Vec<Index>,
}

/// Where to find a record number. The list is sorted by number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Index {
    id: u64,
    /// Position of its `#` in the file.
    at: usize,
    /// Position in `entities`.
    entity: usize,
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

/// Reads a STEP file.
///
/// It reads records and values and knows nothing of what they mean. The input is not trusted:
/// anything that isn't a STEP file is an error that says where.
pub fn read_step(bytes: &[u8]) -> Result<StepFile, StepError> {
    let mut file = StepFile { header: Vec::new(), entities: Vec::new(), index: Vec::new() };
    let result = Reader { bytes, at: 0, pile: Vec::new() }.sections(&mut file);
    // Only now can a number that was used twice show up. It stands before whatever else is wrong.
    file.index.sort_unstable();
    let repeated = file.index.windows(2).filter(|pair| pair[0].id == pair[1].id);
    if let Some(at) = repeated.map(|pair| pair[1].at).min() {
        return Err(StepError { kind: StepErrorKind::DuplicateId, at });
    }
    result.map(|()| file)
}

impl PartialEq for StepFile {
    fn eq(&self, other: &Self) -> bool {
        self.header == other.header && self.entities == other.entities
    }
}

impl StepFile {
    /// The entity with this number.
    pub fn find(&self, id: u64) -> Option<&StepEntity> {
        let place = self.index.binary_search_by_key(&id, |entry| entry.id).ok()?;
        self.entities.get(self.index[place].entity)
    }

    /// Numbers of the entities where any record has exactly this name, in file order.
    pub fn ids_of_type(&self, name: &str) -> Vec<u64> {
        self.entities
            .iter()
            .filter(|entity| entity.records.iter().any(|record| record.name == name))
            .map(|entity| entity.id)
            .collect()
    }

    /// Every number that a value of an entity refers to but no entity has. Rising, each once.
    pub fn missing_refs(&self) -> Vec<u64> {
        let mut missing = Vec::new();
        for record in self.entities.iter().flat_map(|entity| &entity.records) {
            self.collect_missing(&record.values, &mut missing);
        }
        missing.sort_unstable();
        missing.dedup();
        missing
    }

    fn collect_missing(&self, values: &[StepValue], missing: &mut Vec<u64>) {
        for value in values {
            match value {
                StepValue::Ref(id) if self.find(*id).is_none() => missing.push(*id),
                StepValue::List(items) => self.collect_missing(items, missing),
                StepValue::Typed { value, .. } => {
                    self.collect_missing(std::slice::from_ref(value), missing)
                }
                _ => {}
            }
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    /// Values of the lists that are still open.
    pile: Vec<StepValue>,
}

impl Reader<'_> {
    fn sections(&mut self, file: &mut StepFile) -> Result<(), StepError> {
        self.expect_word(b"ISO-10303-21")?;
        self.expect_byte(b';')?;
        self.expect_word(b"HEADER")?;
        self.expect_byte(b';')?;
        loop {
            let name = self.name()?;
            if name == "ENDSEC" {
                break;
            }
            let values = self.list(1)?;
            file.header.push(StepRecord { name, values });
            self.expect_byte(b';')?;
        }
        self.expect_byte(b';')?;

        self.expect_word(b"DATA")?;
        self.expect_byte(b';')?;
        loop {
            // Inside a data section: another record, or its end.
            if self.peek()? == b'#' {
                let at = self.at;
                let id = self.id()?;
                file.index.push(Index { id, at, entity: file.entities.len() });
                let records = self.records()?;
                file.entities.push(StepEntity { id, records });
                continue;
            }
            self.expect_word(b"ENDSEC")?;
            self.expect_byte(b';')?;
            // After it: another data section, or the end of the file.
            if self.peek()? != b'D' {
                break;
            }
            self.expect_word(b"DATA")?;
            self.expect_byte(b';')?;
        }
        self.expect_word(b"END-ISO-10303-21")?;
        self.expect_byte(b';')?;
        self.skip_blanks()?;
        if self.at < self.bytes.len() {
            return Err(self.unexpected());
        }
        Ok(())
    }

    fn error(&self, kind: StepErrorKind, at: usize) -> StepError {
        StepError { kind, at }
    }

    fn unexpected(&self) -> StepError {
        self.error(StepErrorKind::UnexpectedCharacter, self.at)
    }

    fn ended(&self) -> StepError {
        self.error(StepErrorKind::UnexpectedEnd, self.bytes.len())
    }

    /// The byte at `at`, inside a token.
    fn byte(&self) -> Result<u8, StepError> {
        self.bytes.get(self.at).copied().ok_or_else(|| self.ended())
    }

    /// Moves past spaces, tabs, line ends and comments.
    #[inline]
    fn skip_blanks(&mut self) -> Result<(), StepError> {
        match self.bytes.get(self.at) {
            Some(b' ' | b'\t' | b'\r' | b'\n' | b'/') => self.skip_some_blanks(),
            _ => Ok(()),
        }
    }

    fn skip_some_blanks(&mut self) -> Result<(), StepError> {
        while let Some(&b) = self.bytes.get(self.at) {
            match b {
                b' ' | b'\t' | b'\r' | b'\n' => self.at += 1,
                b'/' => {
                    match self.bytes.get(self.at + 1) {
                        None => return Err(self.ended()),
                        Some(b'*') => {}
                        Some(_) => return Err(self.unexpected()),
                    }
                    let body = &self.bytes[self.at + 2..];
                    let close = body.windows(2).position(|pair| pair == b"*/");
                    self.at += 2 + close.ok_or_else(|| self.ended())? + 2;
                }
                _ => break,
            }
        }
        Ok(())
    }

    /// The next byte that isn't blank, without taking it.
    fn peek(&mut self) -> Result<u8, StepError> {
        self.skip_blanks()?;
        self.byte()
    }

    fn expect_byte(&mut self, wanted: u8) -> Result<(), StepError> {
        if self.peek()? != wanted {
            return Err(self.unexpected());
        }
        self.at += 1;
        Ok(())
    }

    fn expect_word(&mut self, word: &[u8]) -> Result<(), StepError> {
        self.skip_blanks()?;
        for &wanted in word {
            if self.byte()? != wanted {
                return Err(self.unexpected());
            }
            self.at += 1;
        }
        Ok(())
    }

    fn name(&mut self) -> Result<String, StepError> {
        let bang = self.peek()? == b'!';
        let start = self.at;
        if bang {
            self.at += 1;
        }
        self.end_of_name()?;
        Ok(self.text_from(start))
    }

    /// Moves past a name without `!`. The byte after it must exist.
    fn end_of_name(&mut self) -> Result<(), StepError> {
        if !matches!(self.byte()?, b'A'..=b'Z' | b'_') {
            return Err(self.unexpected());
        }
        while matches!(self.byte()?, b'A'..=b'Z' | b'_' | b'0'..=b'9') {
            self.at += 1;
        }
        Ok(())
    }

    /// Bytes from `from` to here, which are known to be ASCII.
    fn text_from(&self, from: usize) -> String {
        str::from_utf8(&self.bytes[from..self.at]).unwrap_or_default().to_owned()
    }

    fn digits(&mut self) -> Result<(), StepError> {
        if !self.byte()?.is_ascii_digit() {
            return Err(self.unexpected());
        }
        self.more_digits()
    }

    fn more_digits(&mut self) -> Result<(), StepError> {
        while self.byte()?.is_ascii_digit() {
            self.at += 1;
        }
        Ok(())
    }

    /// The bytes from `from` to here as a number.
    fn parse<T: std::str::FromStr>(&self, from: usize) -> Option<T> {
        str::from_utf8(&self.bytes[from..self.at]).ok()?.parse().ok()
    }

    /// `#` and a number. The caller has seen the `#`.
    fn id(&mut self) -> Result<u64, StepError> {
        let start = self.at;
        self.at += 1;
        self.digits()?;
        self.parse(start + 1).ok_or(self.error(StepErrorKind::InvalidNumber, start))
    }

    /// The rest of an entity after its number, from `=` to `;`.
    fn records(&mut self) -> Result<Vec<StepRecord>, StepError> {
        self.expect_byte(b'=')?;
        let mut records = Vec::new();
        if self.peek()? == b'(' {
            self.at += 1;
            loop {
                records.push(self.record()?);
                if self.peek()? == b')' {
                    break;
                }
            }
            self.at += 1;
        } else {
            records.push(self.record()?);
        }
        self.expect_byte(b';')?;
        Ok(records)
    }

    fn record(&mut self) -> Result<StepRecord, StepError> {
        Ok(StepRecord { name: self.name()?, values: self.list(1)? })
    }

    /// Takes the `(` of a list or typed value that is at level `depth`.
    fn open_bracket(&mut self, depth: usize) -> Result<(), StepError> {
        if self.peek()? != b'(' {
            return Err(self.unexpected());
        }
        if depth > MAX_DEPTH {
            return Err(self.error(StepErrorKind::TooDeep, self.at));
        }
        self.at += 1;
        Ok(())
    }

    fn list(&mut self, depth: usize) -> Result<Vec<StepValue>, StepError> {
        self.open_bracket(depth)?;
        if self.peek()? == b')' {
            self.at += 1;
            return Ok(Vec::new());
        }
        // The values wait in one shared pile, so that each list is made once, at its final size.
        let start = self.pile.len();
        loop {
            let value = self.value(depth)?;
            self.pile.push(value);
            match self.peek()? {
                b',' => self.at += 1,
                b')' => break,
                _ => return Err(self.unexpected()),
            }
        }
        self.at += 1;
        Ok(self.pile.drain(start..).collect())
    }

    /// Reads one value inside a list at level `depth`.
    fn value(&mut self, depth: usize) -> Result<StepValue, StepError> {
        match self.peek()? {
            b'#' => Ok(StepValue::Ref(self.id()?)),
            b'0'..=b'9' | b'-' | b'+' => self.number(),
            b'\'' => Ok(StepValue::Text(self.text()?)),
            b'$' => {
                self.at += 1;
                Ok(StepValue::Null)
            }
            b'*' => {
                self.at += 1;
                Ok(StepValue::Derived)
            }
            b'(' => Ok(StepValue::List(self.list(depth + 1)?)),
            b'.' => {
                self.at += 1;
                let from = self.at;
                self.end_of_name()?;
                let name = self.text_from(from);
                if self.byte()? != b'.' {
                    return Err(self.unexpected());
                }
                self.at += 1;
                Ok(StepValue::Enum(name))
            }
            b'"' => Ok(StepValue::Binary(self.binary()?)),
            _ => {
                let name = self.name()?;
                self.open_bracket(depth + 1)?;
                let value = Box::new(self.value(depth + 1)?);
                self.expect_byte(b')')?;
                Ok(StepValue::Typed { name, value })
            }
        }
    }

    fn number(&mut self) -> Result<StepValue, StepError> {
        let start = self.at;
        let too_large = self.error(StepErrorKind::InvalidNumber, start);
        if matches!(self.byte()?, b'-' | b'+') {
            self.at += 1;
        }
        self.digits()?;
        if self.byte()? != b'.' {
            return self.parse(start).map(StepValue::Integer).ok_or(too_large);
        }
        self.at += 1;
        self.more_digits()?;
        let mut exponent = None;
        if self.byte()? == b'E' {
            self.at += 1;
            exponent = Some(self.at);
            if matches!(self.byte()?, b'-' | b'+') {
                self.at += 1;
            }
            self.digits()?;
        }
        let x = match exponent {
            // Rust's own parser cuts off exponents this long, which only matters when as many
            // zeros make up for them.
            Some(from) if self.at - from > 5 && from - start > 1000 => self.long_real(start, from),
            _ => self.parse(start),
        };
        x.filter(|x: &f64| x.is_finite()).map(StepValue::Real).ok_or(too_large)
    }

    /// The real from `start` to here, whose exponent starts at `exponent`, with the point moved to
    /// behind its first digit that isn't 0.
    fn long_real(&self, start: usize, exponent: usize) -> Option<f64> {
        let text = str::from_utf8(&self.bytes[start..exponent - 1]).ok()?;
        let digits = text.trim_start_matches(['+', '-']);
        let sign = if text.starts_with('-') { "-" } else { "" };
        let Some(first) = digits.find(|c| matches!(c, '1'..='9')) else {
            return format!("{sign}0").parse().ok();
        };
        let point = digits.find('.')?;
        let moved = if first < point { (point - first - 1) as i128 } else { point as i128 - first as i128 };
        // An exponent too long for this can't be made up for by any file.
        let whole = self.parse::<i128>(exponent);
        let negative = self.bytes[exponent] == b'-';
        let exponent = whole.unwrap_or(if negative { i128::MIN / 2 } else { i128::MAX / 2 }) + moved;
        let rest = digits[first + 1..].replace('.', "");
        format!("{sign}{}.{rest}E{}", &digits[first..=first], exponent.clamp(-9999, 9999)).parse().ok()
    }

    fn binary(&mut self) -> Result<String, StepError> {
        self.at += 1;
        let from = self.at;
        if !matches!(self.byte()?, b'0'..=b'3') {
            return Err(self.unexpected());
        }
        while hex_digit(self.byte()?).is_some() {
            self.at += 1;
        }
        if self.byte()? != b'"' {
            return Err(self.unexpected());
        }
        let digits = self.text_from(from);
        self.at += 1;
        Ok(digits)
    }

    /// Text from its opening `'`, which the caller has seen, past its closing one.
    fn text(&mut self) -> Result<String, StepError> {
        self.at += 1;
        let mut out = String::new();
        loop {
            // Everything up to the next special byte stands for itself.
            let from = self.at;
            while self.bytes.get(self.at).is_some_and(|&b| b >= b' ' && b != b'\'' && b != b'\\') {
                self.at += 1;
            }
            let special = self.byte()?;
            match str::from_utf8(&self.bytes[from..self.at]) {
                Ok(plain) => out.push_str(plain),
                Err(e) => return Err(self.error(StepErrorKind::InvalidText, from + e.valid_up_to())),
            }
            match special {
                b'\\' => self.escape(&mut out)?,
                b'\'' => {
                    self.at += 1;
                    // The byte after the text must exist: at least a `)` is still to come.
                    if self.byte()? != b'\'' {
                        return Ok(out);
                    }
                    out.push('\'');
                    self.at += 1;
                }
                b'\r' | b'\n' => self.at += 1,
                _ => return Err(self.error(StepErrorKind::InvalidText, self.at)),
            }
        }
    }

    /// One of the forms that start with `\`.
    fn escape(&mut self, out: &mut String) -> Result<(), StepError> {
        let invalid = self.error(StepErrorKind::InvalidText, self.at);
        self.at += 1;
        let form = self.byte()?;
        self.at += 1;
        match form {
            b'\\' => out.push('\\'),
            b'S' => {
                self.take(b"\\", invalid)?;
                let b = self.byte()?;
                if !(b' '..=b'~').contains(&b) {
                    return Err(invalid);
                }
                out.push(char::from(b + 128));
                self.at += 1;
            }
            b'P' => self.take(b"A\\", invalid)?,
            b'X' => {
                let kind = self.byte()?;
                self.at += 1;
                let digits = match kind {
                    b'\\' => {
                        let code = self.hex(2, invalid)?;
                        out.push(char::from_u32(code).ok_or(invalid)?);
                        return Ok(());
                    }
                    b'2' => 4,
                    b'4' => 8,
                    _ => return Err(invalid),
                };
                self.take(b"\\", invalid)?;
                loop {
                    let mut code = self.hex(digits, invalid)?;
                    if kind == b'2' && (0xD800..0xDC00).contains(&code) {
                        let low = self.hex(digits, invalid)?;
                        if !(0xDC00..0xE000).contains(&low) {
                            return Err(invalid);
                        }
                        code = 0x10000 + (code - 0xD800) * 0x400 + (low - 0xDC00);
                    }
                    out.push(char::from_u32(code).ok_or(invalid)?);
                    if self.byte()? == b'\\' {
                        break;
                    }
                }
                self.take(b"\\X0\\", invalid)?;
            }
            _ => return Err(invalid),
        }
        Ok(())
    }

    /// Moves past exactly these bytes.
    fn take(&mut self, wanted: &[u8], invalid: StepError) -> Result<(), StepError> {
        for &w in wanted {
            if self.byte()? != w {
                return Err(invalid);
            }
            self.at += 1;
        }
        Ok(())
    }

    fn hex(&mut self, digits: usize, invalid: StepError) -> Result<u32, StepError> {
        let mut code = 0;
        for _ in 0..digits {
            code = code * 16 + hex_digit(self.byte()?).ok_or(invalid)?;
            self.at += 1;
        }
        Ok(code)
    }
}

fn hex_digit(b: u8) -> Option<u32> {
    match b {
        b'0'..=b'9' => Some(u32::from(b - b'0')),
        b'A'..=b'F' => Some(u32::from(b - b'A') + 10),
        _ => None,
    }
}
