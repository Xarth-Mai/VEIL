// Existing RestoreCuesOff values 0 and 1 remain compatible
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u32)]
pub enum Journal {
    Idle,
    Applied,
    Applying,
    Restoring,
}
impl Journal {
    pub fn decode(code: u32) -> Result<Self, &'static str> {
        match code {
            0 => Ok(Self::Idle),
            1 => Ok(Self::Applied),
            2 => Ok(Self::Applying),
            3 => Ok(Self::Restoring),
            _ => Err("Invalid adjustment journal"),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Enable,
    Restore,
    Clear,
}
impl Action {
    pub fn plan(state: Journal, on: bool) -> Option<Self> {
        match (state, on) {
            (Journal::Idle, true) => None,
            (Journal::Idle, false) => Some(Self::Enable),
            (_, true) => Some(Self::Restore),
            (_, false) => Some(Self::Clear),
        }
    }
    pub fn run<E: From<&'static str>>(
        self,
        state: Journal,
        read: impl Fn() -> Result<bool, E>,
        write: impl Fn(bool) -> Result<(), E>,
        record: impl Fn(Journal) -> Result<(), E>,
    ) -> Result<(), E> {
        if Self::plan(state, read()?) != Some(self) {
            return Err("Setting changed since confirmation".into());
        }
        if self == Self::Clear {
            return record(Journal::Idle);
        }
        let enable = self == Self::Enable;
        record(if enable {
            Journal::Applying
        } else {
            Journal::Restoring
        })?;
        write(enable)?;
        if read()? != enable {
            return Err("Adjustment verification failed".into());
        }
        record(if enable {
            Journal::Applied
        } else {
            Journal::Idle
        })
    }
}
#[cfg(test)]
mod tests {
    use super::{Action::*, Journal::*};
    use std::cell::Cell;
    #[test]
    fn clearing_never_mutates_a_changed_setting() {
        let result = Clear.run(Applied, || Ok::<_, &str>(true), |_| panic!(), |_| panic!());
        assert!(result.is_err());
        assert!(
            Clear
                .run(
                    Applied,
                    || Ok::<_, &str>(false),
                    |_| panic!(),
                    |v| {
                        assert_eq!(v, Idle);
                        Ok(())
                    }
                )
                .is_ok()
        );
        assert!(super::Journal::decode(4).is_err());
    }
    #[test]
    fn interruption_preserves_the_recovery_intent() {
        let journal = Cell::new(Idle);
        let on = Cell::new(false);
        let read = || Ok::<_, &str>(on.get());
        let record = |v| {
            journal.set(v);
            Ok(())
        };
        let write = |v| {
            on.set(v);
            Ok(())
        };
        assert!(Enable.run(Idle, read, write, |_| Err("storage")).is_err());
        assert!(!on.get());
        assert!(Enable.run(Idle, read, |_| Ok(()), record).is_err());
        assert_eq!(journal.get(), Applying);
        assert_eq!(super::Action::plan(journal.get(), on.get()), Some(Clear));
        Clear.run(journal.get(), read, write, record).unwrap();
        Enable.run(journal.get(), read, write, record).unwrap();
        assert_eq!(journal.get(), Applied);
        assert!(
            Restore
                .run(journal.get(), read, |_| Err("interrupted"), record)
                .is_err()
        );
        assert_eq!(journal.get(), Restoring);
        assert_eq!(super::Action::plan(journal.get(), on.get()), Some(Restore));
        Restore.run(journal.get(), read, write, record).unwrap();
        assert_eq!(journal.get(), Idle);
        assert!(!on.get());
    }
}
