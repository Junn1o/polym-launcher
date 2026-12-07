use keyring_core::{Entry, Error};

pub const TARGET: &str = "Polym/recovery";
const USER: &str = "Polym";

fn entry(target: &str) -> Result<Entry, Error> {
    keyring::Entry::store_status().as_ref().map_err(|_| Error::NoDefaultStore)?;
    #[cfg(windows)]
    {
        let mods = std::collections::HashMap::from([("target", target)]);
        Entry::new_with_modifiers(target, USER, &mods)
    }
    #[cfg(not(windows))]
    {
        Entry::new(target, USER)
    }
}

pub fn read(target: &str) -> Result<Option<String>, Error> {
    match entry(target)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(Error::NoEntry) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn write(target: &str, value: &str) -> Result<(), Error> {
    entry(target)?.set_password(value)
}

pub fn delete(target: &str) -> Result<(), Error> {
    match entry(target)?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Touches the real OS credential store, so it only runs on request.
    #[test]
    #[ignore]
    fn os_store_round_trip() {
        let target = "Polym/recovery-selftest";
        delete(target).unwrap();
        assert_eq!(read(target).unwrap(), None);
        write(target, "{\"v\":1}").unwrap();
        assert_eq!(read(target).unwrap().as_deref(), Some("{\"v\":1}"));
        write(target, "{\"v\":2}").unwrap();
        assert_eq!(read(target).unwrap().as_deref(), Some("{\"v\":2}"));
        delete(target).unwrap();
        assert_eq!(read(target).unwrap(), None);
    }
}
