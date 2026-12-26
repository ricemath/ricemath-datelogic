//! Parsing text with an explicit pattern.
//!
//! A pattern is a regular expression in which percent directives read date and time fields.
//! This module has a small regular-expression engine (literals, `.`, classes, groups,
//! alternation, the quantifiers `* + ? {n,m}` with lazy forms, and the anchors `^` and `$`) and a
//! table of directives. The scenarios of `pattern-parsing` fix these rules:
//!
//! * The pattern has no anchors of its own: text before and after the match is ignored.
//! * `%%` is a percent sign, `%t` a tab, and a percent sign before any other sign that is not a
//!   letter or a digit is that sign. A percent sign before a letter that is no directive, and
//!   before a digit, stays as written. A percent sign at the end is dropped.
//! * A date needs month and day (the year is optional), or a day of the year. A year alone is
//!   accepted and not used. A time needs hour and minute. Week dates need year and week.
//! * A week date gives the first day of the week. A weekday in the pattern must be that day.
//! * A local time that occurs two times is read in standard time unless the text names a zone.
//! * The text `0` and the empty text are empty.
//! * A pattern that is not a correct regular expression is rejected before the text is read.

use crate::calendar;
use crate::error::Error;
use crate::language::WordTable;
use crate::parse::short_year;
use crate::settings::{Clock, Context};
use crate::week::{WeekOneRule, WeekRules};
use crate::zone::data::load_zone;
use crate::zone::names::{Arg, ZoneNames, parse_offset_text};
use crate::zone::period::{epoch_from_fields, fields_of, period_at_utc, periods_at_wall_in};
use std::cell::Cell;

/// Why a pattern parse gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The pattern is not a valid regular expression. The request has no status.
    InvalidRegex,
    /// The pattern is correct and the text does not match it.
    NoMatch,
    /// An error with a code: `pattern/...` for the text, `pattern-error/...` for the pattern.
    Error(Error),
}

/// The instant that a pattern parse read, and the offset of the zone that the text named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternValue {
    /// Seconds from 1970-01-01 00:00:00 UTC.
    pub utc: i64,
    /// Seconds east of UTC in the zone of the text (the local zone when the text names none).
    pub offset: i64,
}

const MAX_LENGTH: usize = 2000;
const MAX_TEXT: usize = 100_000;
const STEP_LIMIT: usize = 400_000;

const YEAR: usize = 0;
const MONTH: usize = 1;
const DAY: usize = 2;
const HOUR: usize = 3;
const MINUTE: usize = 4;
const SECOND: usize = 5;
const WEEKDAY: usize = 6;
const MERIDIEM: usize = 7;
const ZONE: usize = 8;
const EPOCH: usize = 9;
const YDAY: usize = 10;
const ISO_YEAR: usize = 11;
const ISO_WEEK: usize = 12;
const SUN_YEAR: usize = 13;
const SUN_WEEK: usize = 14;
const SLOTS: usize = 15;

fn slot_of(letter: char) -> usize {
    match letter {
        'Y' | 'y' => YEAR,
        'm' | 'f' | 'b' | 'h' | 'B' => MONTH,
        'd' | 'e' | 'E' => DAY,
        'H' | 'k' | 'I' | 'i' => HOUR,
        'M' => MINUTE,
        'S' => SECOND,
        'w' | 'a' | 'A' | 'v' => WEEKDAY,
        'p' => MERIDIEM,
        'Z' | 'z' | 'N' => ZONE,
        's' | 'o' => EPOCH,
        'j' => YDAY,
        'G' => ISO_YEAR,
        'W' => ISO_WEEK,
        'L' => SUN_YEAR,
        _ => SUN_WEEK,
    }
}

const DIRECTIVES: &str = "YymfbhBjdeEvaAwHkiIpMSZzNsoGWLU";

/// A composite directive: the pattern that it stands for.
fn composite(letter: char, us_order: bool) -> Option<&'static str> {
    Some(match letter {
        'c' => "%a %b %e %H:%M:%S %Y",
        'C' | 'u' => "%a %b %e %H:%M:%S %Z %Y",
        'g' => "%a, %d %b %Y %H:%M:%S %Z",
        'D' => "%m/%d/%y",
        'x' if us_order => "%m/%d/%y",
        'x' => "%d/%m/%y",
        'r' => "%I:%M:%S %p",
        'R' => "%H:%M",
        'T' | 'X' => "%H:%M:%S",
        'V' => "%m%d%H%M%y",
        'Q' => "%Y%m%d",
        'q' => "%Y%m%d%H%M%S",
        'P' => "%Y%m%d%H:%M:%S",
        'O' => "%Y-%m-%dT%H:%M:%S",
        'F' => "%A, %B %e, %Y",
        'K' => "%Y-%j",
        'J' => "%G-W%W-%w",
        _ => return None,
    })
}

fn expand(pattern: &str, us_order: bool) -> Vec<char> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' && i + 1 < chars.len() {
            match composite(chars[i + 1], us_order) {
                Some(text) => out.extend(text.chars()),
                None => out.extend([chars[i], chars[i + 1]]),
            }
            i += 2;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

#[derive(Clone, Debug)]
struct Class {
    ranges: Vec<(char, char)>,
    negated: bool,
}

impl Class {
    fn has(&self, c: char) -> bool {
        self.ranges.iter().any(|&(a, b)| a <= c && c <= b) != self.negated
    }
}

#[derive(Clone, Debug)]
enum Node {
    Char(char),
    Any,
    Class(Class),
    Start,
    End,
    Dir(char),
    Alt(Vec<Vec<Node>>),
    Repeat(Box<Node>, usize, usize, bool),
}

fn escape_class(c: char) -> Option<Class> {
    let digits = vec![('0', '9')];
    let word = vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')];
    let space = vec![(' ', ' '), ('\t', '\r')];
    let (ranges, negated) = match c {
        'd' => (digits, false),
        'D' => (digits, true),
        'w' => (word, false),
        'W' => (word, true),
        's' => (space, false),
        'S' => (space, true),
        _ => return None,
    };
    Some(Class { ranges, negated })
}

struct Compiler {
    chars: Vec<char>,
    at: usize,
    letters: Vec<char>,
}

impl Compiler {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn alternation(&mut self, depth: usize) -> Result<Node, Failure> {
        let mut branches = vec![Vec::new()];
        loop {
            match self.peek() {
                None => break,
                Some(')') if depth == 0 => return Err(Failure::InvalidRegex),
                Some(')') => break,
                Some('|') => {
                    self.at += 1;
                    branches.push(Vec::new());
                }
                Some(_) => {
                    if let Some(atom) = self.atom(depth)? {
                        let atom = self.quantifier(atom)?;
                        if let Some(branch) = branches.last_mut() {
                            branch.push(atom);
                        }
                    }
                }
            }
        }
        Ok(Node::Alt(branches))
    }

    fn atom(&mut self, depth: usize) -> Result<Option<Node>, Failure> {
        let Some(c) = self.peek() else {
            return Ok(None);
        };
        self.at += 1;
        Ok(Some(match c {
            '%' => return Ok(self.percent()),
            '(' => {
                if self.chars[self.at..].starts_with(&['?', ':']) {
                    self.at += 2;
                } else if self.peek() == Some('?') {
                    self.at += 1;
                    if self.peek() == Some('P') {
                        self.at += 1;
                    }
                    if self.peek() != Some('<') {
                        return Err(Failure::InvalidRegex);
                    }
                    while self.peek().is_some_and(|c| c != '>') {
                        self.at += 1;
                    }
                    if self.peek().is_none() {
                        return Err(Failure::InvalidRegex);
                    }
                    self.at += 1;
                }
                let inner = self.alternation(depth + 1)?;
                if self.peek() != Some(')') {
                    return Err(Failure::InvalidRegex);
                }
                self.at += 1;
                inner
            }
            '[' => self.class()?,
            '.' => Node::Any,
            '^' => Node::Start,
            '$' => Node::End,
            '*' | '+' | '?' => return Err(Failure::InvalidRegex),
            '\\' => {
                let e = self.peek().ok_or(Failure::InvalidRegex)?;
                self.at += 1;
                match (escape_class(e), e) {
                    (Some(class), _) => Node::Class(class),
                    (None, 'n') => Node::Char('\n'),
                    (None, 't') => Node::Char('\t'),
                    (None, 'r') => Node::Char('\r'),
                    _ => Node::Char(e),
                }
            }
            other => Node::Char(other),
        }))
    }

    fn percent(&mut self) -> Option<Node> {
        let c = self.peek()?;
        if DIRECTIVES.contains(c) {
            self.at += 1;
            self.letters.push(c);
            return Some(Node::Dir(c));
        }
        match c {
            't' => {
                self.at += 1;
                Some(Node::Char('\t'))
            }
            c if !c.is_alphanumeric() => {
                self.at += 1;
                Some(Node::Char(c))
            }
            _ => Some(Node::Char('%')),
        }
    }

    fn class(&mut self) -> Result<Node, Failure> {
        let mut negated = false;
        if self.peek() == Some('^') {
            negated = true;
            self.at += 1;
        }
        let mut ranges = Vec::new();
        let mut first = true;
        loop {
            let c = self.peek().ok_or(Failure::InvalidRegex)?;
            self.at += 1;
            if c == ']' && !first {
                break;
            }
            first = false;
            let low = if c == '\\' {
                let e = self.peek().ok_or(Failure::InvalidRegex)?;
                self.at += 1;
                if let Some(class) = escape_class(e).filter(|k| !k.negated) {
                    ranges.extend(class.ranges);
                    continue;
                }
                match e {
                    'n' => '\n',
                    't' => '\t',
                    other => other,
                }
            } else {
                c
            };
            if self.peek() == Some('-') && self.chars.get(self.at + 1).is_some_and(|&n| n != ']') {
                let high = self.chars[self.at + 1];
                self.at += 2;
                if high < low {
                    return Err(Failure::InvalidRegex);
                }
                ranges.push((low, high));
            } else {
                ranges.push((low, low));
            }
        }
        Ok(Node::Class(Class { ranges, negated }))
    }

    fn quantifier(&mut self, atom: Node) -> Result<Node, Failure> {
        let (min, max) = match self.peek() {
            Some('*') => (0, usize::MAX),
            Some('+') => (1, usize::MAX),
            Some('?') => (0, 1),
            Some('{') => match self.braces() {
                Some(bounds) => bounds,
                None => return Ok(atom),
            },
            _ => return Ok(atom),
        };
        self.at += 1;
        let lazy = self.peek() == Some('?');
        if lazy {
            self.at += 1;
        }
        if matches!(self.peek(), Some('*' | '+')) || min > 1000 || (max != usize::MAX && max < min)
        {
            return Err(Failure::InvalidRegex);
        }
        Ok(Node::Repeat(Box::new(atom), min, max, !lazy))
    }

    /// Reads `{n}`, `{n,}` or `{n,m}` at the current place and leaves the position on the
    /// closing brace; `None` (and no move) when the text is not a quantifier.
    fn braces(&mut self) -> Option<(usize, usize)> {
        let rest: String = self.chars[self.at + 1..].iter().collect();
        let close = rest.find('}')?;
        let body = &rest[..close];
        let (low, high) = match body.split_once(',') {
            Some((a, b)) => (a, Some(b)),
            None => (body, None),
        };
        let number = |s: &str| (!s.is_empty() && s.len() < 6).then(|| s.parse::<usize>().ok())?;
        let min = number(low)?;
        let max = match high {
            None => min,
            Some("") => usize::MAX,
            Some(b) => number(b)?,
        };
        self.at += 1 + body.chars().count();
        Some((min, max))
    }
}

struct Compiled {
    root: Node,
    letters: Vec<char>,
}

fn compile(pattern: &str, us_order: bool) -> Result<Compiled, Failure> {
    let mut compiler = Compiler {
        chars: expand(pattern, us_order),
        at: 0,
        letters: Vec::new(),
    };
    let root = compiler.alternation(0)?;
    Ok(Compiled {
        root,
        letters: compiler.letters,
    })
}

/// Checks the directives of a pattern: completeness first, then repeated fields.
fn check(letters: &[char], has_option: bool) -> Result<(), Error> {
    let has = |set: &str| letters.iter().any(|c| set.contains(*c));
    let count = |set: &str| letters.iter().filter(|c| set.contains(**c)).count();
    if has("GW") && !(has("G") && has("W")) {
        return Err(Error::PatternErrorIsoWeekIncomplete);
    }
    if has("LU") && !(has("L") && has("U")) {
        return Err(Error::PatternErrorSundayWeekIncomplete);
    }
    if has("j") && has("mfbhBdeE") {
        return Err(Error::PatternErrorDayTwice);
    }
    let month = has("mfbhB");
    let day = has("deE");
    if !has("j") && (month != day) {
        return Err(Error::PatternErrorDateIncomplete);
    }
    if has("HkIiMSp") && !(has("HkIi") && has("M")) {
        return Err(Error::PatternErrorTimeIncomplete);
    }
    if count("YyGL") > 1 {
        return Err(Error::PatternErrorYearTwice);
    }
    if count("mfbhBWU") > 1 {
        return Err(Error::PatternErrorMonthTwice);
    }
    if count("deEj") > 1 {
        return Err(Error::PatternErrorDayTwice);
    }
    let twice = [
        ("HkIi", Error::PatternErrorHourTwice),
        ("M", Error::PatternErrorMinuteTwice),
        ("S", Error::PatternErrorSecondTwice),
        ("wvaA", Error::PatternErrorWeekdayTwice),
        ("p", Error::PatternErrorMeridiemTwice),
        ("ZzN", Error::PatternErrorZoneTwice),
    ];
    for (set, error) in twice {
        if count(set) > 1 {
            return Err(error);
        }
    }
    if (letters.is_empty() && !has_option)
        || (!letters.is_empty() && !has("YymfbhBjdeEHkiIMSpsoGWLUaAvwZzN"))
    {
        return Err(Error::PatternErrorDateIncomplete);
    }
    Ok(())
}

#[derive(Clone, Default)]
struct Cap {
    set: bool,
    n: i64,
    flag: bool,
    zone: String,
    abbr: Option<String>,
    /// The zone text is a link name that is not an abbreviation (such as `Japan`).
    link: bool,
    /// The zone is a letter of RFC 822 for an unknown word, which no zone of the data has.
    letter: bool,
}

fn cap(_letter: char, n: i64, flag: bool) -> Cap {
    Cap {
        set: true,
        n,
        flag,
        ..Cap::default()
    }
}

struct Matcher<'a> {
    text: Vec<char>,
    words: &'a WordTable,
    english: bool,
    steps: Cell<usize>,
}

type Caps = Vec<Cap>;
type Cont<'k> = &'k mut dyn FnMut(usize, &mut Caps) -> bool;

fn number_of(chars: &[char]) -> i64 {
    chars
        .iter()
        .fold(0, |n, c| n * 10 + i64::from(c.to_digit(10).unwrap_or(0)))
}

impl Matcher<'_> {
    fn digits(&self, pos: usize, min: usize, max: usize) -> Vec<(usize, i64)> {
        let mut avail = 0;
        while avail < max && self.text.get(pos + avail).is_some_and(char::is_ascii_digit) {
            avail += 1;
        }
        (min..=avail)
            .rev()
            .map(|n| (pos + n, number_of(&self.text[pos..pos + n])))
            .collect()
    }

    fn names(&self, pos: usize, list: &[Vec<String>]) -> Vec<(usize, usize)> {
        let mut found = Vec::new();
        for (index, forms) in list.iter().enumerate() {
            for form in forms {
                let length = form.chars().count();
                if length > 0 && pos + length <= self.text.len() {
                    let slice: String = self.text[pos..pos + length].iter().collect();
                    if slice.to_lowercase() == form.to_lowercase() {
                        found.push((length, index));
                    }
                }
            }
        }
        found.sort_by_key(|f| std::cmp::Reverse(f.0));
        found.into_iter().map(|(l, i)| (pos + l, i)).collect()
    }

    fn candidates(&self, letter: char, pos: usize) -> Vec<(usize, Cap)> {
        let plain = |list: Vec<(usize, i64)>, flag: bool| -> Vec<(usize, Cap)> {
            list.into_iter()
                .map(|(end, n)| (end, cap(letter, n, flag)))
                .collect()
        };
        let padded = |from: usize| from + usize::from(self.text.get(from) == Some(&' '));
        match letter {
            'Y' | 'G' | 'L' => plain(self.digits(pos, 4, 4), false),
            'y' => plain(self.digits(pos, 2, 2), true),
            'm' | 'd' | 'H' | 'M' | 'S' | 'W' | 'U' => plain(self.digits(pos, 2, 2), false),
            'I' => plain(self.digits(pos, 1, 2), true),
            'f' | 'e' | 'k' => plain(self.digits(padded(pos), 1, 2), false),
            'i' => plain(self.digits(padded(pos), 1, 2), true),
            'j' => plain(self.digits(pos, 3, 3), false),
            'w' => plain(self.digits(pos, 1, 1), false)
                .into_iter()
                .filter(|(_, c)| (1..=7).contains(&c.n))
                .map(|(end, mut c)| {
                    c.n = 1 << if c.n == 0 { 7 } else { c.n };
                    (end, c)
                })
                .collect(),
            'E' => {
                let mut out = Vec::new();
                if self.english {
                    let word: String = self.text[pos..]
                        .iter()
                        .take_while(|c| c.is_ascii_alphabetic() || **c == '-')
                        .collect::<String>()
                        .to_lowercase();
                    for cut in (1..=word.len()).rev() {
                        if let Some(n) = word
                            .get(..cut)
                            .and_then(crate::parse_text::day_ordinal_word)
                        {
                            out.push((pos + cut, cap(letter, n, false)));
                        }
                    }
                }
                for (end, n) in self.digits(pos, 1, 2) {
                    let tail: String = self.text[end..self.text.len().min(end + 2)]
                        .iter()
                        .collect::<String>()
                        .to_lowercase();
                    let right = match (n % 10, n % 100) {
                        (_, 11..=13) => "th",
                        (1, _) => "st",
                        (2, _) => "nd",
                        (3, _) => "rd",
                        _ => "th",
                    };
                    if tail == right {
                        out.push((end + 2, cap(letter, n, false)));
                    } else if self.text.get(end) == Some(&'.') {
                        out.push((end + 1, cap(letter, n, false)));
                    }
                    out.push((end, cap(letter, n, false)));
                }
                out
            }
            'b' | 'h' | 'B' => {
                let list: Vec<Vec<String>> = self
                    .words
                    .months
                    .iter()
                    .map(|n| {
                        std::iter::once(n.full.clone())
                            .chain(n.short.clone())
                            .collect()
                    })
                    .collect();
                self.names(pos, &list)
                    .into_iter()
                    .map(|(end, i)| (end, cap(letter, i64::try_from(i + 1).unwrap_or(0), false)))
                    .collect()
            }
            'a' | 'A' => {
                let list: Vec<Vec<String>> = self
                    .words
                    .weekdays
                    .iter()
                    .map(|n| {
                        std::iter::once(n.full.clone())
                            .chain(n.short.clone())
                            .collect()
                    })
                    .collect();
                self.names(pos, &list)
                    .into_iter()
                    .map(|(end, i)| (end, cap(letter, 1 << (i + 1), false)))
                    .collect()
            }
            'v' => {
                let list: Vec<Vec<String>> = ["M", "T", "W", "Th", "F", "Sa", "S"]
                    .iter()
                    .map(|s| vec![(*s).to_owned()])
                    .collect();
                self.names(pos, &list)
                    .into_iter()
                    .map(|(end, i)| (end, cap(letter, 1 << (i + 1), false)))
                    .collect()
            }
            'p' if self.english => {
                let list = vec![vec!["AM".to_owned()], vec!["PM".to_owned()]];
                self.names(pos, &list)
                    .into_iter()
                    .map(|(end, i)| (end, cap(letter, i64::try_from(i).unwrap_or(0), false)))
                    .collect()
            }
            'Z' => {
                let mut end = pos;
                while self
                    .text
                    .get(end)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_'))
                {
                    end += 1;
                }
                let token: String = self.text[pos..end].iter().collect();
                match resolve_zone(&token) {
                    Some((zone, abbr)) if end > pos => {
                        let mut c = cap(letter, 0, false);
                        c.zone = zone;
                        c.abbr = abbr;
                        c.link = crate::zone::data::link_target(&token).is_some()
                            && !token.bytes().all(|b| b.is_ascii_uppercase());
                        vec![(end, c)]
                    }
                    None if token.bytes().all(|b| b.is_ascii_uppercase()) && end > pos => {
                        // RFC 822, section 5.1: a letter names a zone (the signs of that
                        // table are the reverse of the usual signs, and this reading keeps
                        // them). The first letter of an unknown word decides.
                        let hours = match token.as_bytes()[0] {
                            b @ b'A'..=b'I' => -i64::from(b - b'A' + 1),
                            b @ b'K'..=b'M' => -i64::from(b - b'K' + 10),
                            b @ b'N'..=b'Y' => i64::from(b - b'N' + 1),
                            b'Z' => 0,
                            _ => return Vec::new(),
                        };
                        let mut c = cap(letter, hours * 3600, true);
                        c.letter = true;
                        vec![(end, c)]
                    }
                    _ => Vec::new(),
                }
            }
            'z' | 'N' => {
                let mut out = Vec::new();
                if letter == 'z' && self.text.get(pos) == Some(&'Z') {
                    out.push((pos + 1, cap(letter, 0, true)));
                }
                for length in [9, 7, 6, 5, 3] {
                    if pos + length <= self.text.len() {
                        let slice: String = self.text[pos..pos + length].iter().collect();
                        if let Some(offset) = parse_offset_text(&slice) {
                            out.push((pos + length, cap(letter, i64::from(offset), true)));
                        }
                    }
                }
                out
            }
            's' | 'o' => {
                let (negative, start) = if self.text.get(pos) == Some(&'-') {
                    (true, pos + 1)
                } else {
                    (false, pos)
                };
                plain(self.digits(start, 1, 15), letter == 'o')
                    .into_iter()
                    .flat_map(|(end, mut c)| {
                        if negative {
                            c.n = -c.n;
                        }
                        // A fraction of a second is read and cut off.
                        let mut fraction = end;
                        if self.text.get(end) == Some(&'.') {
                            fraction = end + 1;
                            while self.text.get(fraction).is_some_and(char::is_ascii_digit) {
                                fraction += 1;
                            }
                        }
                        if fraction > end + 1 {
                            vec![(fraction, c.clone()), (end, c)]
                        } else {
                            vec![(end, c)]
                        }
                    })
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn tick(&self) -> bool {
        self.steps.set(self.steps.get() + 1);
        self.steps.get() <= STEP_LIMIT
    }

    fn sequence(&self, nodes: &[Node], pos: usize, caps: &mut Caps, k: Cont) -> bool {
        let Some((first, rest)) = nodes.split_first() else {
            return k(pos, caps);
        };
        self.node(first, pos, caps, &mut |p, c| self.sequence(rest, p, c, k))
    }

    fn node(&self, node: &Node, pos: usize, caps: &mut Caps, k: Cont) -> bool {
        if !self.tick() {
            return false;
        }
        match node {
            Node::Char(c) => self.text.get(pos) == Some(c) && k(pos + 1, caps),
            Node::Any => self.text.get(pos).is_some_and(|&c| c != '\n') && k(pos + 1, caps),
            Node::Class(class) => {
                self.text.get(pos).is_some_and(|&c| class.has(c)) && k(pos + 1, caps)
            }
            Node::Start => pos == 0 && k(pos, caps),
            Node::End => pos == self.text.len() && k(pos, caps),
            Node::Alt(branches) => branches
                .iter()
                .any(|branch| self.sequence(branch, pos, caps, k)),
            Node::Dir(letter) => {
                let slot = slot_of(*letter);
                for (end, found) in self.candidates(*letter, pos) {
                    let old = std::mem::replace(&mut caps[slot], found);
                    if k(end, caps) {
                        return true;
                    }
                    caps[slot] = old;
                }
                false
            }
            Node::Repeat(inner, min, max, greedy) => {
                self.repeat(inner, (*min, *max, *greedy), 0, pos, caps, k)
            }
        }
    }

    fn repeat(
        &self,
        inner: &Node,
        bounds: (usize, usize, bool),
        count: usize,
        pos: usize,
        caps: &mut Caps,
        k: Cont,
    ) -> bool {
        let (min, max, greedy) = bounds;
        let more = |caps: &mut Caps, k: Cont| -> bool {
            count < max
                && self.node(inner, pos, caps, &mut |p, c| {
                    (p != pos || count < min) && self.repeat(inner, bounds, count + 1, p, c, k)
                })
        };
        let may_stop = count >= min;
        if greedy {
            if more(caps, k) {
                return true;
            }
            may_stop && k(pos, caps)
        } else {
            if may_stop && k(pos, caps) {
                return true;
            }
            more(caps, k)
        }
    }
}

/// A zone from the text of a directive `%Z`: the zone name, and the abbreviation when the text
/// is an abbreviation.
fn resolve_zone(token: &str) -> Option<(String, Option<String>)> {
    let names = ZoneNames::new();
    if let Some(name) = names.lookup_name(token) {
        return Some((name, None));
    }
    if token.len() >= 2 && token.bytes().all(|b| b.is_ascii_uppercase()) {
        if let Ok(Some(name)) = names.resolve_first(&[Arg::Text(token.to_owned())]) {
            return Some((name, Some(token.to_owned())));
        }
    }
    None
}

fn invalid_date<T>(_: T) -> Error {
    Error::PatternInvalidDate
}

fn local_of(zone: &str, utc: i64) -> Result<[i64; 6], Error> {
    let period = period_at_utc(zone, utc)
        .map_err(|_| Error::PatternInvalidInZone)?
        .ok_or(Error::PatternInvalidInZone)?;
    Ok(fields_of(utc + i64::from(period.utoff)))
}

enum Source {
    Local,
    Offset(i64),
    Named(String, Option<String>),
}

/// The instant of a local time in the zone of the text, and the offset of that zone then.
fn wall_to_utc(wall: i64, source: &Source, local_zone: &str) -> Result<(i64, i64), Error> {
    if !(1..=9999).contains(&fields_of(wall)[0]) {
        return Err(Error::PatternInvalidDate);
    }
    let (name, abbr) = match source {
        Source::Offset(offset) => return Ok((wall - offset, *offset)),
        Source::Named(name, abbr) => (name.as_str(), abbr.as_deref()),
        Source::Local => (local_zone, None),
    };
    let data = load_zone(name).map_err(|_| Error::PatternInvalidInZone)?;
    let found = periods_at_wall_in(&data, wall);
    let chosen = match abbr {
        Some(a) => found
            .iter()
            .find(|p| p.abbreviation.eq_ignore_ascii_case(a)),
        None => found.iter().find(|p| !p.is_dst).or(found.first()),
    };
    let period = chosen.ok_or(Error::PatternInvalidInZone)?;
    Ok((wall - i64::from(period.utoff), i64::from(period.utoff)))
}

fn week_rules(ctx: &Context, first_weekday: i64) -> Result<WeekRules, Error> {
    let rule = ctx
        .get("weekonerule")
        .ok()
        .and_then(|text| WeekOneRule::parse(&text).ok())
        .unwrap_or_else(|| WeekRules::default().rule());
    WeekRules::new(first_weekday, rule).map_err(invalid_date)
}

fn evaluate(caps: &Caps, ctx: &Context) -> Result<PatternValue, Error> {
    let local_zone = ctx.zone().unwrap_or("Etc/UTC");
    let (Clock::Fixed(clock) | Clock::Running(clock)) = ctx.clock() else {
        return Err(Error::PatternUnrecognized);
    };
    let now_utc = epoch_from_fields(&clock.fields.map(i64::from)).map_err(invalid_date)?;
    let now = local_of(local_zone, now_utc)?;
    let source = if caps[ZONE].set {
        let z = &caps[ZONE];
        if z.flag {
            Source::Offset(z.n)
        } else {
            Source::Named(z.zone.clone(), z.abbr.clone())
        }
    } else {
        Source::Local
    };
    if caps[EPOCH].set {
        let e = &caps[EPOCH];
        let (utc, offset) = if e.flag {
            wall_to_utc(e.n, &source, local_zone)?
        } else {
            if !(1..=9999).contains(&fields_of(e.n)[0]) {
                return Err(Error::PatternInvalidDate);
            }
            let offset = match &source {
                Source::Offset(o) => *o,
                Source::Local => zone_offset(local_zone, e.n)?,
                Source::Named(name, _) => zone_offset(name, e.n)?,
            };
            (e.n, offset)
        };
        return Ok(PatternValue { utc, offset });
    }
    let year = if caps[YEAR].set && caps[YEAR].flag {
        short_year(caps[YEAR].n, ctx.short_year_rule(), now[0])
    } else if caps[YEAR].set {
        caps[YEAR].n
    } else {
        now[0]
    };
    // A Sunday-week date with one weekday names that day of the week. An ISO week date keeps
    // its strict rule: the weekday must be the first day of the week.
    let in_week = |start: (i64, i64, i64), first: i64| -> Result<(i64, i64, i64), Error> {
        let mask = caps[WEEKDAY].n;
        if !caps[WEEKDAY].set || mask.count_ones() != 1 {
            return Ok(start);
        }
        let weekday = i64::from(mask.trailing_zeros());
        let number = calendar::day_number(start.0, start.1, start.2).map_err(invalid_date)?;
        let shifted = number + (weekday - first).rem_euclid(7);
        calendar::date_of_day_number(shifted).map_err(invalid_date)
    };
    let date = if caps[ISO_YEAR].set {
        let start = week_date(&week_rules(ctx, 1)?, caps[ISO_YEAR].n, caps[ISO_WEEK].n)?;
        // A single weekday names a day inside the ISO week (ISO 8601 week date). With a time in the
        // pattern the weekday must be the first day of the week (scenarios PTN edges).
        let mask = caps[WEEKDAY].n;
        if caps[WEEKDAY].set && mask.count_ones() == 1 && !caps[HOUR].set {
            let wd = i64::from(mask.trailing_zeros());
            let number = calendar::day_number(start.0, start.1, start.2).map_err(invalid_date)?
                + (wd + 6) % 7;
            calendar::date_of_day_number(number).map_err(invalid_date)?
        } else {
            start
        }
    } else if caps[SUN_YEAR].set {
        in_week(
            week_date(&week_rules(ctx, 7)?, caps[SUN_YEAR].n, caps[SUN_WEEK].n)?,
            7,
        )?
    } else if caps[YDAY].set {
        let length = if calendar::is_leap_year(year) {
            366
        } else {
            365
        };
        let j = caps[YDAY].n;
        if !(1..=length).contains(&j) {
            return Err(Error::PatternInvalidDate);
        }
        let number = calendar::day_number(year, 1, 1).map_err(invalid_date)? + j - 1;
        calendar::date_of_day_number(number).map_err(invalid_date)?
    } else if caps[MONTH].set && caps[DAY].set {
        let (month, day) = (caps[MONTH].n, caps[DAY].n);
        let length = i64::from(calendar::days_in_month(year, month).map_err(invalid_date)?);
        if !(1..=length).contains(&day) {
            return Err(Error::PatternInvalidDate);
        }
        (year, month, day)
    } else {
        (now[0], now[1], now[2])
    };
    if caps[WEEKDAY].set {
        let weekday = i64::from(calendar::weekday(date.0, date.1, date.2).map_err(invalid_date)?);
        if caps[WEEKDAY].n & (1 << weekday) == 0 {
            return Err(Error::PatternWrongWeekday);
        }
    }
    let time_given = caps[HOUR].set || caps[MINUTE].set || caps[SECOND].set || caps[MERIDIEM].set;
    let (mut hour, minute, second) = if time_given {
        (caps[HOUR].n, caps[MINUTE].n, caps[SECOND].n)
    } else if ctx
        .get("omittedtime")
        .is_ok_and(|v| v.eq_ignore_ascii_case("curr"))
    {
        (now[3], now[4], now[5])
    } else {
        (0, 0, 0)
    };
    if caps[HOUR].flag {
        if !(1..=12).contains(&hour) {
            return Err(Error::PatternInvalidDate);
        }
        if caps[MERIDIEM].set {
            hour = hour % 12 + 12 * caps[MERIDIEM].n;
        }
    }
    // Hours of a 24-hour clock past noon cannot be after midday.
    if !caps[HOUR].flag && caps[MERIDIEM].set && caps[MERIDIEM].n == 1 && hour > 12 {
        return Err(Error::PatternInvalidDate);
    }
    let midnight_end = hour == 24 && minute == 0 && second == 0;
    if !(0..=23).contains(&hour) && !midnight_end || minute > 59 || second > 59 {
        return Err(Error::PatternInvalidDate);
    }
    let base = epoch_from_fields(&[date.0, date.1, date.2, 0, 0, 0]).map_err(invalid_date)?;
    let wall = base + hour * 3600 + minute * 60 + second;
    let (utc, offset) = wall_to_utc(wall, &source, local_zone)?;
    Ok(PatternValue { utc, offset })
}

fn zone_offset(zone: &str, utc: i64) -> Result<i64, Error> {
    let period = period_at_utc(zone, utc)
        .map_err(|_| Error::PatternInvalidInZone)?
        .ok_or(Error::PatternInvalidInZone)?;
    Ok(i64::from(period.utoff))
}

fn week_date(rules: &WeekRules, year: i64, week: i64) -> Result<(i64, i64, i64), Error> {
    if week < 1 || week > rules.weeks_in_year(year).map_err(invalid_date)? {
        return Err(Error::PatternInvalidDate);
    }
    rules.week_start(year, week).map_err(invalid_date)
}

/// Reads `text` with `pattern` in the context `ctx` and the words `words`.
///
/// The pattern is a regular expression with percent directives; see the module documentation
/// for the rules. The text is searched without anchors.
///
/// # Errors
/// [`Failure::InvalidRegex`] when the pattern is not a valid regular expression;
/// [`Failure::Error`] with a `pattern-error/...` error when the pattern is not correct and with
/// a `pattern/...` error when the text has an impossible value; [`Failure::NoMatch`] when the
/// text does not match. No input makes the function panic.
///
/// # References
///
/// - Method: `docs/methods/pattern.md#parse_with_pattern` (definition).
/// - Sources: none needed; see the method section.
pub fn parse_with_pattern(
    pattern: &str,
    text: &str,
    ctx: &Context,
    words: &WordTable,
) -> Result<PatternValue, Failure> {
    if pattern.chars().count() > MAX_LENGTH || text.chars().count() > MAX_TEXT {
        return Err(Failure::Error(Error::PatternUnrecognized));
    }
    let compiled = compile(pattern, ctx.us_order())?;
    check(&compiled.letters, pattern.contains("%<")).map_err(Failure::Error)?;
    if text.is_empty() || text == "0" {
        return Err(Failure::Error(Error::PatternEmpty));
    }
    // The `native` flag (wording of text sessions) is not a difference of language.
    let mut plain_words = words.clone();
    plain_words.extra.native = false;
    let matcher = Matcher {
        text: text.chars().collect(),
        words,
        english: plain_words == WordTable::english(),
        steps: Cell::new(0),
    };
    let nodes = std::slice::from_ref(&compiled.root);
    for start in 0..=matcher.text.len() {
        let mut caps: Caps = vec![Cap::default(); SLOTS];
        let mut found = None;
        let mut end = start;
        let matched = matcher.sequence(nodes, start, &mut caps, &mut |p, c| {
            found = Some(c.clone());
            end = p;
            true
        });
        if matched {
            let caps = found.unwrap_or(caps);
            // Text after epoch seconds is bad input: it is refused and not dropped.
            if caps[EPOCH].set && end < matcher.text.len() {
                return Err(Failure::Error(Error::PatternUnrecognized));
            }
            // An epoch count has no wall clock, so only a zone that the text names by a link
            // name, or an offset that a real zone can have (a multiple of 15 minutes), is known.
            if caps[EPOCH].set && !caps[EPOCH].flag && caps[ZONE].set {
                let z = &caps[ZONE];
                let known = if z.flag {
                    z.n % 900 == 0 && !z.letter
                } else {
                    z.link
                };
                if !known && (compiled.letters.contains(&'Z') || z.flag) {
                    return Err(Failure::Error(Error::PatternErrorUnknownZone));
                }
            }
            return evaluate(&caps, ctx).map_err(Failure::Error);
        }
        if matcher.steps.get() > STEP_LIMIT {
            break;
        }
    }
    Err(Failure::NoMatch)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(pattern: &str, text: &str) -> Result<PatternValue, Failure> {
        parse_with_pattern(pattern, text, &Context::fixed(), &WordTable::english())
    }

    #[test]
    fn a_date_and_time_are_read() {
        let value = read("%Y-%m-%d %H:%M", "2040-02-29 16:05").unwrap();
        assert_eq!(value.utc, 2_214_144_300);
    }

    #[test]
    fn a_wrong_form_gives_a_typed_error_and_no_panic() {
        assert_eq!(read("(%Y", "2040"), Err(Failure::InvalidRegex));
        assert_eq!(read("*", "x"), Err(Failure::InvalidRegex));
        assert_eq!(read("[a", "x"), Err(Failure::InvalidRegex));
        assert_eq!(
            read("%Y-%m-%d", ""),
            Err(Failure::Error(Error::PatternEmpty))
        );
        assert_eq!(
            read("%Y-%m-%d", "2039-02-29"),
            Err(Failure::Error(Error::PatternInvalidDate))
        );
        assert_eq!(read("%Y-%m-%d", "text"), Err(Failure::NoMatch));
        assert_eq!(
            read("%d", "5"),
            Err(Failure::Error(Error::PatternErrorDateIncomplete))
        );
    }

    #[test]
    fn long_input_and_nested_repeats_end() {
        let long = "x".repeat(MAX_LENGTH + 1);
        assert!(read(&long, "x").is_err());
        let text = "a".repeat(60);
        assert!(read("(a*)*b%Y-%m-%d", &text).is_err());
    }

    #[test]
    fn a_week_date_and_its_weekday_must_agree() {
        assert!(read("%G-W%W-%w", "2040-W09-1").is_ok());
        assert_eq!(
            read("%G-W%W-%w", "2040-W09-3").unwrap().utc,
            read("%G-W%W-%w", "2040-W09-1").unwrap().utc + 2 * 86_400
        );
        assert_eq!(
            read("%G-W%W-%w %H:%M", "2040-W09-3 16:05"),
            Err(Failure::Error(Error::PatternWrongWeekday))
        );
    }

    #[test]
    fn a_sunday_week_and_its_weekday_name_the_day() {
        let monday = read("%L-%U-%w", "2040-09-1").unwrap();
        let tuesday = read("%L-%U-%w", "2040-09-2").unwrap();
        assert_eq!(tuesday.utc - monday.utc, 86400);
        assert!(read("%L-%U-%w", "2040-09-0").is_err());
    }

    #[test]
    fn text_after_epoch_seconds_is_refused() {
        assert!(read("%s", "221").is_ok());
        assert_eq!(
            read("%s", "221?"),
            Err(Failure::Error(Error::PatternUnrecognized))
        );
    }
}
