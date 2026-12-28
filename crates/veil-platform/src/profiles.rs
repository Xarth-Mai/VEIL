//! Per-user drafts only. Enrollment and disclosure require a separate application contract.

#[cfg(all(windows, target_arch = "x86_64"))]
mod vault;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unsupported,
    InvalidInput,
    Unavailable,
    InvalidRecord,
    NotFound,
    Limit,
}

pub enum Request<'a> {
    Create(&'a str),
    List,
    Show(&'a str),
}

pub struct Summary {
    pub id: String,
    pub revision: u64,
}

fn valid_scope(scope: &str) -> bool {
    (1..=64).contains(&scope.len())
        && scope
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_.".contains(&b))
        && scope.as_bytes()[0].is_ascii_alphanumeric()
}

fn valid_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

pub fn execute(request: Request<'_>) -> Result<Vec<Summary>, Error> {
    match request {
        Request::Create(scope) if !valid_scope(scope) => return Err(Error::InvalidInput),
        Request::Show(id) if !valid_id(id) => return Err(Error::InvalidInput),
        _ => {}
    }
    #[cfg(all(windows, target_arch = "x86_64"))]
    return vault::execute(request);
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    Err(Error::Unsupported)
}

#[cfg(any(test, all(windows, target_arch = "x86_64")))]
mod record {
    use super::*;
    use serde::{Deserialize, Serialize};
    use zeroize::{Zeroize, Zeroizing};

    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(super) struct Draft {
        schema_version: u32,
        profile_id: String,
        scope_id: String,
        revision: u64,
        derivation_version: u32,
        created_at_unix: u64,
        pseudonym: String,
    }

    impl Drop for Draft {
        fn drop(&mut self) {
            self.pseudonym.zeroize();
        }
    }

    impl Draft {
        pub(super) fn new(scope: &str, random: &[u8; 32], now: u64) -> Self {
            let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect();
            Self {
                schema_version: 1,
                profile_id: hex(&random[..16]),
                scope_id: scope.into(),
                revision: 1,
                derivation_version: 1,
                created_at_unix: now,
                pseudonym: hex(&random[16..]),
            }
        }

        pub(super) fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Error> {
            serde_json::to_vec(self)
                .map(Zeroizing::new)
                .map_err(|_| Error::InvalidRecord)
        }

        pub(super) fn decode(scope: &str, data: &[u8]) -> Result<Summary, Error> {
            let draft: Self = serde_json::from_slice(data).map_err(|_| Error::InvalidRecord)?;
            if draft.schema_version != 1
                || draft.revision != 1
                || draft.derivation_version != 1
                || !valid_scope(scope)
                || draft.scope_id != scope
                || draft.created_at_unix == 0
                || !valid_id(&draft.profile_id)
                || !valid_id(&draft.pseudonym)
                || draft.profile_id == draft.pseudonym
            {
                return Err(Error::InvalidRecord);
            }
            Ok(Summary {
                id: draft.profile_id.clone(),
                revision: draft.revision,
            })
        }
    }

    #[test]
    fn protected_payload_round_trip_rejects_wrong_binding_or_revision() {
        let mut random = [1; 32];
        random[16..].fill(2);
        let mut draft = Draft::new("team.one", &random, 123);
        let data = draft.encode().unwrap();
        let summary = Draft::decode("team.one", &data).unwrap();
        assert_eq!(summary.id, "01".repeat(16));
        assert_eq!(summary.revision, 1);
        assert!(Draft::decode("other", &data).is_err());
        assert!(Draft::decode("team.one", &data[..data.len() - 1]).is_err());
        draft.revision = 2;
        assert!(Draft::decode("team.one", &draft.encode().unwrap()).is_err());
    }
}

#[cfg(any(test, all(windows, target_arch = "x86_64")))]
const LIMIT: usize = 256;

#[cfg(any(test, all(windows, target_arch = "x86_64")))]
fn resolve(
    request: Request<'_>,
    mut rows: Vec<(String, Summary)>,
    create: impl FnOnce(&str) -> Result<Summary, Error>,
) -> Result<Vec<Summary>, Error> {
    if rows.iter().enumerate().any(|(i, (scope, summary))| {
        rows[..i]
            .iter()
            .any(|(other, item)| scope == other || summary.id == item.id)
    }) {
        return Err(Error::InvalidRecord);
    }
    match request {
        Request::List => {
            rows.sort_by(|a, b| a.1.id.cmp(&b.1.id));
            Ok(rows.into_iter().map(|(_, summary)| summary).collect())
        }
        Request::Show(id) => rows
            .into_iter()
            .find(|(_, s)| s.id == id)
            .map(|(_, s)| vec![s])
            .ok_or(Error::NotFound),
        Request::Create(scope) => {
            if let Some(index) = rows.iter().position(|(name, _)| name == scope) {
                return Ok(vec![rows.swap_remove(index).1]);
            }
            if rows.len() >= LIMIT {
                return Err(Error::Limit);
            }
            create(scope).map(|item| vec![item])
        }
    }
}

#[test]
fn repeat_creation_never_replaces_a_draft() {
    let row = || {
        (
            "app".to_owned(),
            Summary {
                id: "01".repeat(16),
                revision: 1,
            },
        )
    };
    let no_write = |_: &str| -> Result<Summary, Error> { panic!("unexpected write") };
    let result = resolve(Request::Create("app"), vec![row()], no_write).unwrap();
    assert_eq!(result[0].id, row().1.id);
    assert!(matches!(
        resolve(Request::Create("app"), vec![row(), row()], no_write),
        Err(Error::InvalidRecord)
    ));
    assert!(matches!(
        resolve(Request::Show(&"02".repeat(16)), vec![row()], no_write),
        Err(Error::NotFound)
    ));
    assert!(matches!(
        resolve(Request::Create("other"), vec![row()], |_| Err(
            Error::Unavailable
        )),
        Err(Error::Unavailable)
    ));
}

#[test]
fn full_store_allows_reuse_but_never_evicts_another_scope() {
    assert!(valid_scope(&"a".repeat(64)));
    assert!(!valid_scope(&"a".repeat(65)));
    let rows = || {
        (0..LIMIT)
            .map(|i| {
                (
                    format!("app{i}"),
                    Summary {
                        id: format!("{i:032x}"),
                        revision: 1,
                    },
                )
            })
            .collect()
    };
    let no_write = |_: &str| -> Result<Summary, Error> { panic!("unexpected write") };
    assert!(resolve(Request::Create("app0"), rows(), no_write).is_ok());
    assert!(matches!(
        resolve(Request::Create("extra"), rows(), no_write),
        Err(Error::Limit)
    ));
}
