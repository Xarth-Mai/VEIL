//! Per-user drafts only. Enrollment and disclosure require a separate application contract.

#[cfg(any(test, all(windows, target_arch = "x86_64")))]
mod record;
#[cfg(all(windows, target_arch = "x86_64"))]
mod vault;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unsupported,
    InvalidInput,
    Unavailable,
    InvalidRecord,
    NotFound,
    Conflict,
    Limit,
}

pub enum Request<'a> {
    Create(&'a str),
    CreateNew(&'a str),
    List,
    Show(&'a str),
    Rotate(&'a str, u64),
}

pub struct Summary {
    pub id: String,
    pub scope: String,
    pub revision: u64,
    pub aliases: usize,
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
        Request::Create(scope) | Request::CreateNew(scope) if !valid_scope(scope) => {
            return Err(Error::InvalidInput);
        }
        Request::Rotate(_, 0) => return Err(Error::InvalidInput),
        Request::Show(id) | Request::Rotate(id, _) if !valid_id(id) => {
            return Err(Error::InvalidInput);
        }
        _ => {}
    }
    #[cfg(all(windows, target_arch = "x86_64"))]
    return vault::execute(request);
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    Err(Error::Unsupported)
}
