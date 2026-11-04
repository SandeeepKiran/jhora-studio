//! JHora adds each chart that it opens to its recent-file list in the registry, when it closes.
//! A person's own JHora shows that list. So the tool saves the list before JHora starts
//! and puts it back after JHora closes.

use std::io;

use winreg::RegKey;
use winreg::RegValue;
use winreg::enums::{HKEY_CURRENT_USER, KEY_ALL_ACCESS, KEY_READ};

const KEY: &str = r"Software\Jagannatha Hora\Jagannatha Hora\Recent File List";

pub struct Snapshot {
    existed: bool,
    values: Vec<(String, RegValue<'static>)>,
}

pub fn snapshot() -> io::Result<Snapshot> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    match user.open_subkey_with_flags(KEY, KEY_READ) {
        Ok(key) => {
            let values = key.enum_values().collect::<io::Result<Vec<_>>>()?;
            Ok(Snapshot { existed: true, values })
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Snapshot { existed: false, values: Vec::new() }),
        Err(error) => Err(error),
    }
}

pub fn restore(snapshot: &Snapshot) -> io::Result<()> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    if !snapshot.existed {
        return match user.delete_subkey_all(KEY) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    let (key, _) = user.create_subkey_with_flags(KEY, KEY_ALL_ACCESS)?;
    let current: Vec<String> = key.enum_values().map(|v| v.map(|(name, _)| name)).collect::<io::Result<_>>()?;
    for name in current {
        if !snapshot.values.iter().any(|(saved, _)| *saved == name) {
            key.delete_value(&name)?;
        }
    }
    for (name, value) in &snapshot.values {
        key.set_raw_value(name, value)?;
    }
    Ok(())
}
