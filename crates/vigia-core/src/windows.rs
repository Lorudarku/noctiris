use super::{Session, Snapshot};
use std::io;
use winreg::enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE};
use winreg::RegKey;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

pub(super) fn read(session: &Session) -> io::Result<Snapshot> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let mut result = Snapshot::new("windows-run");
    let key = match user.open_subkey_with_flags(RUN, KEY_QUERY_VALUE) {
        Ok(key) => key,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(result),
        Err(e) => return Err(e),
    };
    for item in key.enum_values() {
        let (name, value) = item?;
        if !name.is_empty() {
            result.entries.push(session.entry(name, &format!("{:?}", value.vtype), &value.bytes));
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Solo en la máquina temporal de CI o con autorización local"]
    fn read_current_user() {
        assert!(read(&Session::default()).is_ok());
    }
}
