use super::{Error, Request, Summary, valid_id, valid_scope};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

pub(super) const LIMIT: usize = 256;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Draft {
    schema_version: u32,
    profile_id: String,
    pub(super) scope_id: String,
    revision: u64,
    derivation_version: u32,
    created_at_unix: u64,
    pseudonym: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    devices: Option<Devices>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Devices {
    storage: String,
    network: String,
    display: String,
}

impl Drop for Devices {
    fn drop(&mut self) {
        self.storage.zeroize();
        self.network.zeroize();
        self.display.zeroize();
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        self.pseudonym.zeroize();
    }
}

fn token(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Draft {
    fn new(scope: &str, random: &[u8; 80], now: u64) -> Self {
        Self {
            schema_version: 2,
            profile_id: token(&random[..16]),
            scope_id: scope.into(),
            revision: 1,
            derivation_version: 1,
            created_at_unix: now,
            pseudonym: token(&random[16..32]),
            devices: Some(Devices {
                storage: token(&random[32..48]),
                network: token(&random[48..64]),
                display: token(&random[64..]),
            }),
        }
    }

    fn aliases(&self) -> Vec<&str> {
        let mut values = vec![self.pseudonym.as_str()];
        if let Some(d) = &self.devices {
            values.extend([d.storage.as_str(), d.network.as_str(), d.display.as_str()]);
        }
        values
    }

    fn check(&self) -> Result<(), Error> {
        let values = self.aliases();
        if !matches!(
            (self.schema_version, self.revision, self.devices.is_some()),
            (1, 1, false) | (2, 1.., true)
        ) || self.derivation_version != 1
            || self.created_at_unix == 0
            || !valid_scope(&self.scope_id)
            || !valid_id(&self.profile_id)
            || values
                .iter()
                .enumerate()
                .any(|(i, v)| !valid_id(v) || self.profile_id == *v || values[..i].contains(v))
        {
            return Err(Error::InvalidRecord);
        }
        Ok(())
    }

    pub(super) fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Error> {
        self.check()?;
        serde_json::to_vec(self)
            .map(Zeroizing::new)
            .map_err(|_| Error::InvalidRecord)
    }

    pub(super) fn decode(scope: &str, data: &[u8]) -> Result<Self, Error> {
        let draft: Self = serde_json::from_slice(data).map_err(|_| Error::InvalidRecord)?;
        draft.check()?;
        if draft.scope_id != scope {
            return Err(Error::InvalidRecord);
        }
        Ok(draft)
    }

    fn summary(&self) -> Summary {
        Summary {
            id: self.profile_id.clone(),
            scope: self.scope_id.clone(),
            revision: self.revision,
            aliases: self.aliases().len(),
        }
    }
}

pub(super) fn resolve(
    request: Request<'_>,
    mut rows: Vec<Draft>,
    random: impl FnOnce() -> Result<Zeroizing<[u8; 80]>, Error>,
    now: u64,
    save: impl FnOnce(&Draft) -> Result<(), Error>,
) -> Result<Vec<Summary>, Error> {
    if rows.iter().enumerate().any(|(i, row)| {
        rows[..i]
            .iter()
            .any(|other| row.scope_id == other.scope_id || row.profile_id == other.profile_id)
    }) {
        return Err(Error::InvalidRecord);
    }
    let find = |id: &str| {
        rows.iter()
            .find(|d| d.profile_id == id)
            .ok_or(Error::NotFound)
    };
    let draft = match request {
        Request::List => {
            rows.sort_by(|a, b| a.scope_id.cmp(&b.scope_id));
            return Ok(rows.iter().map(Draft::summary).collect());
        }
        Request::Show(id) => return Ok(vec![find(id)?.summary()]),
        Request::Create(scope) | Request::CreateNew(scope) => {
            if let Some(existing) = rows.iter().find(|d| d.scope_id == scope) {
                if matches!(request, Request::CreateNew(_)) {
                    return Err(Error::Conflict);
                }
                return Ok(vec![existing.summary()]);
            }
            if rows.len() >= LIMIT {
                return Err(Error::Limit);
            }
            let draft = Draft::new(scope, &*random()?, now);
            if rows.iter().any(|r| r.profile_id == draft.profile_id) {
                return Err(Error::Conflict);
            }
            draft
        }
        Request::Rotate(id, revision) => {
            let existing = find(id)?;
            if existing.revision != revision {
                return Err(Error::Conflict);
            }
            let mut next = Draft::new(&existing.scope_id, &*random()?, existing.created_at_unix);
            next.profile_id.clone_from(&existing.profile_id);
            next.revision = revision.checked_add(1).ok_or(Error::Limit)?;
            let old = existing.aliases();
            if next.aliases().iter().any(|v| old.contains(v)) {
                return Err(Error::Conflict);
            }
            next
        }
    };
    draft.check()?;
    save(&draft)?;
    Ok(vec![draft.summary()])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(i: u8) -> Zeroizing<[u8; 80]> {
        Zeroizing::new(std::array::from_fn(|n| i + (n / 16) as u8))
    }
    fn initial() -> Draft {
        Draft::new("team.one", &sample(1), 123)
    }
    fn no_write(_: &Draft) -> Result<(), Error> {
        panic!("unexpected write")
    }
    fn no_random() -> Result<Zeroizing<[u8; 80]>, Error> {
        panic!("unexpected generation")
    }

    #[test]
    fn simultaneous_first_creation_cannot_silently_reuse_another_set() {
        assert!(matches!(
            resolve(
                Request::CreateNew("team.one"),
                vec![initial()],
                no_random,
                1,
                no_write
            ),
            Err(Error::Conflict)
        ));
        let created = resolve(
            Request::CreateNew("team.one"),
            vec![],
            || Ok(sample(1)),
            1,
            |_| Ok(()),
        )
        .unwrap();
        assert_eq!(created[0].revision, 1);
    }

    #[test]
    fn rotation_replaces_every_alias_but_preserves_management_identity() {
        let old = initial();
        let id = old.profile_id.clone();
        let mut persisted = old.encode().unwrap();
        for revision in 1..=3 {
            let before = Draft::decode("team.one", &persisted).unwrap();
            let rows = resolve(
                Request::Rotate(&id, revision),
                vec![Draft::decode("team.one", &persisted).unwrap()],
                || Ok(sample(10 * revision as u8)),
                456,
                |d| {
                    persisted = d.encode()?;
                    Ok(())
                },
            )
            .unwrap();
            let after = Draft::decode("team.one", &persisted).unwrap();
            assert!(
                after
                    .aliases()
                    .iter()
                    .all(|v| !before.aliases().contains(v))
            );
            assert_eq!(after.created_at_unix, 123);
            assert_eq!(rows[0].aliases, 4);
            assert_eq!(rows[0].id, id);
            assert_eq!(rows[0].revision, revision + 1);
        }
    }

    #[test]
    fn stale_and_failed_operations_do_not_report_success() {
        let id = initial().profile_id.clone();
        assert!(matches!(
            resolve(
                Request::Rotate(&id, 2),
                vec![initial()],
                no_random,
                1,
                no_write
            ),
            Err(Error::Conflict)
        ));
        assert!(matches!(
            resolve(
                Request::Rotate(&id, 1),
                vec![initial()],
                || Ok(sample(1)),
                1,
                no_write
            ),
            Err(Error::Conflict)
        ));
        assert!(matches!(
            resolve(
                Request::Rotate(&id, 1),
                vec![initial()],
                || Err(Error::Unavailable),
                1,
                no_write
            ),
            Err(Error::Unavailable)
        ));
        assert!(matches!(
            resolve(
                Request::Rotate(&id, 1),
                vec![initial()],
                || Ok(sample(20)),
                1,
                |_| Err(Error::Unavailable)
            ),
            Err(Error::Unavailable)
        ));
        assert!(matches!(
            resolve(
                Request::List,
                vec![initial(), initial()],
                no_random,
                1,
                no_write
            ),
            Err(Error::InvalidRecord)
        ));
    }

    #[test]
    fn old_drafts_upgrade_only_on_explicit_rotation() {
        let mut old = initial();
        old.schema_version = 1;
        old.devices = None;
        let data = old.encode().unwrap();
        assert!(Draft::decode("other", &data).is_err());
        assert!(Draft::decode("team.one", &data[..data.len() - 1]).is_err());
        let read = || vec![Draft::decode("team.one", &data).unwrap()];
        let rows = resolve(Request::Create("team.one"), read(), no_random, 1, no_write).unwrap();
        assert_eq!(rows[0].aliases, 1);
        let rows = resolve(
            Request::Rotate(&rows[0].id, 1),
            read(),
            || Ok(sample(20)),
            1,
            |_| Ok(()),
        )
        .unwrap();
        assert_eq!(rows[0].aliases, 4);
        old.revision = 2;
        assert!(old.encode().is_err());
    }

    #[test]
    fn full_store_allows_reuse_but_never_evicts_another_scope() {
        assert!(valid_scope(&"a".repeat(64)));
        assert!(!valid_scope(&"a".repeat(65)));
        let rows = || {
            (0..LIMIT)
                .map(|i| {
                    let mut d = initial();
                    d.scope_id = format!("app{i}");
                    d.profile_id = format!("{i:032x}");
                    d
                })
                .collect()
        };
        assert!(resolve(Request::Create("app0"), rows(), no_random, 1, no_write).is_ok());
        assert!(matches!(
            resolve(Request::Create("extra"), rows(), no_random, 1, no_write),
            Err(Error::Limit)
        ));
    }
}
