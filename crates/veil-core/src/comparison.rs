//! Each expected method gets a slot even when its collector has not returned
use crate::ValueState;

pub struct Module {
    pub name: &'static str,
    pub fields: Vec<Field>,
}

pub struct Field {
    pub id: String,
    pub original: Option<String>,
    pub configured: Option<String>,
    pub rule: Rule,
    pub reads: Vec<ReadResult>,
}

pub enum Rule {
    Exact,
    Unsigned,
}

pub struct ReadResult {
    pub method: String,
    pub state: Option<ValueState>,
    pub error: Option<String>,
    pub previous_valid: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Check {
    Unsupported,
    Unread,
    Unconfigured,
    Match,
    Incomplete,
    Mismatch,
}

impl ReadResult {
    pub fn raw(&self) -> Option<&str> {
        match &self.state {
            Some(ValueState::Present(s)) => Some(s),
            _ => None,
        }
    }
}

impl Field {
    pub fn check(&self, read: &ReadResult) -> Check {
        use Check::*;
        let actual = match &read.state {
            Some(ValueState::Unsupported) if read.error.is_none() => return Unsupported,
            None if read.error.is_none() => return Unread,
            Some(ValueState::Present(s)) if !s.trim().is_empty() && read.error.is_none() => s,
            _ => return Incomplete,
        };
        let Some(target) = &self.configured else {
            return match self.rule {
                Rule::Unsigned if actual.trim().parse::<u64>().is_err() => Incomplete,
                _ => Unconfigured,
            };
        };
        if target.trim().is_empty() {
            return Incomplete;
        }
        let equal = match self.rule {
            Rule::Exact => actual == target,
            Rule::Unsigned => match (actual.trim().parse::<u64>(), target.trim().parse::<u64>()) {
                (Ok(a), Ok(b)) => a == b,
                _ => return Incomplete,
            },
        };
        if equal { Match } else { Mismatch }
    }

    pub fn summary(&self) -> Check {
        let mut seen = std::collections::HashSet::new();
        aggregate(self.reads.iter().map(|r| {
            let result = self.check(r);
            if r.method.trim().is_empty() || !seen.insert(&r.method) && result != Check::Mismatch {
                Check::Incomplete
            } else {
                result
            }
        }))
    }
}

pub(crate) fn aggregate(results: impl IntoIterator<Item = Check>) -> Check {
    use Check::*;
    let mut status = Unsupported;
    for next in results {
        status = match (status, next) {
            (_, Mismatch) => return Mismatch,
            (Incomplete, _) | (_, Incomplete) => Incomplete,
            (Unsupported, s) | (s, Unsupported) => s,
            (a, b) if a == b => a,
            _ => Incomplete,
        };
    }
    status
}

#[test]
fn strict_comparison_keeps_raw_evidence() {
    use Check::*;
    let mut f = Field {
        id: "build".into(),
        original: None,
        configured: Some("42".into()),
        rule: Rule::Unsigned,
        reads: vec![],
    };
    assert_eq!(f.summary(), Unsupported);
    let slot = |method: &str, state| ReadResult {
        method: method.into(),
        state,
        previous_valid: None,
        error: None,
    };
    f.reads.push(slot("a", None));
    assert_eq!(f.summary(), Unread);
    f.reads
        .push(slot("b", Some(ValueState::Present(" 0042 ".into()))));
    assert_eq!(f.summary(), Incomplete);
    f.reads[0].state = Some(ValueState::Unsupported);
    assert_eq!(f.summary(), Match);
    assert_eq!(f.reads[1].raw(), Some(" 0042 "));
    f.reads[0].state = Some(ValueState::Failed);
    assert_eq!(f.summary(), Incomplete);
    f.reads
        .push(slot("c", Some(ValueState::Present("43".into()))));
    for _ in 0..3 {
        f.reads.rotate_left(1);
        assert_eq!(f.summary(), Mismatch)
    }
    f.reads[2].state = Some(ValueState::Present("bad".into()));
    assert_eq!(f.summary(), Incomplete);
    f.reads.remove(2);
    f.reads.remove(0);
    f.rule = Rule::Exact;
    assert_eq!(f.summary(), Mismatch);
    f.configured = None;
    assert_eq!(f.summary(), Unconfigured);
}

#[test]
fn all_pass_matrix_is_order_independent() {
    use Check::*;
    for (a, b, expected) in [
        (Unsupported, Unsupported, Unsupported),
        (Unsupported, Unread, Unread),
        (Unsupported, Match, Match),
        (Unread, Match, Incomplete),
        (Match, Match, Match),
        (Incomplete, Match, Incomplete),
        (Incomplete, Unread, Incomplete),
        (Unconfigured, Unsupported, Unconfigured),
        (Mismatch, Incomplete, Mismatch),
        (Mismatch, Unread, Mismatch),
        (Mismatch, Match, Mismatch),
    ] {
        assert_eq!(aggregate([a, b]), expected);
        assert_eq!(aggregate([b, a]), expected);
    }
}
