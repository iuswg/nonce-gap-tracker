use std::collections::{BTreeMap, HashMap};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxRecord {
    pub address: String,
    pub nonce: u64,
    pub hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    MissingField(&'static str),
    BadValue(&'static str),
    UnterminatedString,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingField(name) => write!(f, "missing field: {name}"),
            Self::BadValue(name) => write!(f, "bad value: {name}"),
            Self::UnterminatedString => write!(f, "unterminated string"),
        }
    }
}

#[derive(Debug, Default)]
pub struct Tracker {
    by_address: HashMap<String, BTreeMap<u64, usize>>,
}

impl Tracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, tx: TxRecord) {
        let bucket = self.by_address.entry(tx.address).or_default();
        *bucket.entry(tx.nonce).or_insert(0) += 1;
    }

    pub fn report(&self, address: &str, start: u64) -> GapReport {
        let mut report = GapReport {
            address: address.to_string(),
            start,
            observed: 0,
            unique: 0,
            gaps: Vec::new(),
            duplicates: Vec::new(),
            next_nonce: start,
        };
        let Some(bucket) = self.by_address.get(address) else {
            return report;
        };
        let mut expected = start;
        for (&nonce, &count) in bucket {
            report.observed += count;
            report.unique += 1;
            if count > 1 {
                report.duplicates.push(nonce);
            }
            if nonce < expected {
                continue;
            }
            if nonce > expected {
                report.gaps.push((expected, nonce - 1));
            }
            expected = nonce.saturating_add(1);
        }
        report.next_nonce = expected;
        report
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapReport {
    pub address: String,
    pub start: u64,
    pub observed: usize,
    pub unique: usize,
    pub gaps: Vec<(u64, u64)>,
    pub duplicates: Vec<u64>,
    pub next_nonce: u64,
}

impl GapReport {
    pub fn is_clean(&self) -> bool {
        self.gaps.is_empty() && self.duplicates.is_empty()
    }

    pub fn gaps_label(&self) -> String {
        format_ranges(&self.gaps)
    }

    pub fn duplicates_label(&self) -> String {
        if self.duplicates.is_empty() {
            "none".to_string()
        } else {
            self.duplicates
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",")
        }
    }
}

fn format_ranges(ranges: &[(u64, u64)]) -> String {
    if ranges.is_empty() {
        return "none".to_string();
    }
    ranges
        .iter()
        .map(|(start, end)| {
            if start == end {
                start.to_string()
            } else {
                format!("{start}..{end}")
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn parse_json_line(line: &str) -> Result<TxRecord, ParseError> {
    let address = extract_string(line, "address")?.ok_or(ParseError::MissingField("address"))?;
    let nonce = extract_u64(line, "nonce")?.ok_or(ParseError::MissingField("nonce"))?;
    let hash = extract_string(line, "hash")?;
    Ok(TxRecord {
        address,
        nonce,
        hash,
    })
}

fn extract_string(input: &str, key: &str) -> Result<Option<String>, ParseError> {
    let Some(start) = value_start(input, key) else {
        return Ok(None);
    };
    let index = skip_ws(input, start);
    if input[index..].starts_with("null") {
        return Ok(None);
    }
    parse_string(input, index).map(|(value, _)| Some(value))
}

fn extract_u64(input: &str, key: &str) -> Result<Option<u64>, ParseError> {
    let Some(start) = value_start(input, key) else {
        return Ok(None);
    };
    parse_number(input, start).map(|(value, _)| Some(value))
}

fn value_start(input: &str, key: &str) -> Option<usize> {
    let needle = format!("{}{}{}", '"', key, '"');
    let position = input.find(&needle)?;
    let after_key = position + needle.len();
    let colon = input[after_key..].find(':')?;
    Some(after_key + colon + 1)
}

fn skip_ws(input: &str, mut index: usize) -> usize {
    let bytes = input.as_bytes();
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    index
}

fn parse_string(input: &str, start: usize) -> Result<(String, usize), ParseError> {
    let bytes = input.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return Err(ParseError::BadValue("string"));
    }
    let mut value = String::new();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Ok((value, index + 1)),
            byte if byte < 0x20 => return Err(ParseError::BadValue("control character")),
            byte => value.push(byte as char),
        }
        index += 1;
    }
    Err(ParseError::UnterminatedString)
}

fn parse_number(input: &str, start: usize) -> Result<(u64, usize), ParseError> {
    let bytes = input.as_bytes();
    let mut index = skip_ws(input, start);
    let first = index;
    let mut value = 0u64;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add((bytes[index] - b'0') as u64))
            .ok_or(ParseError::BadValue("nonce"))?;
        index += 1;
    }
    if index == first {
        return Err(ParseError::BadValue("nonce"));
    }
    Ok((value, index))
}
