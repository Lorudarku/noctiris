use super::{Session, Snapshot};
use std::io;
use winreg::enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE};
use winreg::{RegKey, RegValue};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

// Las pruebas con datos ficticios no llaman a esta función. Si cambia, hay que
// comprobar a mano que solo pide KEY_QUERY_VALUE y que no descarta errores.
pub(super) fn read(session: &Session) -> io::Result<Snapshot> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let key = present(user.open_subkey_with_flags(RUN, KEY_QUERY_VALUE))?;
    collect(session, key.iter().flat_map(RegKey::enum_values))
}

// Solo la ausencia de la clave equivale a una fuente vacía. Cualquier otro
// fallo de apertura, como el acceso denegado, sigue siendo un error.
fn present<T>(opened: io::Result<T>) -> io::Result<Option<T>> {
    match opened {
        Ok(key) => Ok(Some(key)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

// El primer fallo descarta lo leído hasta entonces, sea cual sea su causa. Una
// captura parcial haría pasar por retiradas las entradas que faltan.
fn collect<'a>(
    session: &Session,
    values: impl IntoIterator<Item = io::Result<(String, RegValue<'a>)>>,
) -> io::Result<Snapshot> {
    let mut result = Snapshot::new("windows-run");
    for item in values {
        let (name, value) = item?;
        // El valor predeterminado de la clave no tiene nombre.
        if !name.is_empty() {
            let kind = format!("{:?}", value.vtype);
            result
                .entries
                .push(session.entry(name, &kind, &value.bytes));
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use winreg::enums::REG_SZ;

    // Códigos de error de Windows, los mismos que devuelve winreg.
    const FILE_NOT_FOUND: i32 = 2;
    const PATH_NOT_FOUND: i32 = 3;
    const ACCESS_DENIED: i32 = 5;
    const KEY_DELETED: i32 = 1018;

    const COMMAND: &str = r"C:\Ficticio\faro.exe --clave dato-privado";

    type Value = io::Result<(String, RegValue<'static>)>;

    fn value(name: &str) -> Value {
        let bytes: Vec<u8> = COMMAND.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let value = RegValue {
            bytes: bytes.into(),
            vtype: REG_SZ,
        };
        Ok((name.to_owned(), value))
    }

    fn failure<T>(code: i32) -> io::Result<T> {
        Err(io::Error::from_raw_os_error(code))
    }

    // Mismo recorrido que read, con la clave y sus valores simulados.
    fn capture(opened: io::Result<Vec<Value>>) -> io::Result<Snapshot> {
        collect(&Session::default(), present(opened)?.into_iter().flatten())
    }

    fn error(opened: io::Result<Vec<Value>>) -> io::Error {
        capture(opened).err().expect("se esperaba un error")
    }

    #[test]
    fn missing_key_is_a_valid_empty_capture() {
        for code in [FILE_NOT_FOUND, PATH_NOT_FOUND] {
            let snapshot = capture(failure(code)).unwrap();
            assert_eq!(snapshot.source, "windows-run");
            assert!(snapshot.entries.is_empty());
            assert_eq!(snapshot.skipped, 0);
        }
    }

    #[test]
    fn other_open_failures_are_errors() {
        assert_eq!(
            error(failure(ACCESS_DENIED)).kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(
            error(failure(KEY_DELETED)).raw_os_error(),
            Some(KEY_DELETED)
        );
    }

    #[test]
    fn unnamed_value_is_ignored() {
        let snapshot = capture(Ok(vec![value(""), value("Faro")])).unwrap();
        let names: Vec<_> = snapshot.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["Faro"]);
        assert_eq!(snapshot.skipped, 0);
        assert!(capture(Ok(vec![value("")])).unwrap().entries.is_empty());
    }

    #[test]
    fn failure_after_a_valid_value_discards_the_capture() {
        // FILE_NOT_FOUND solo significa «vacía» al abrir la clave, no al enumerar.
        for code in [ACCESS_DENIED, KEY_DELETED, FILE_NOT_FOUND] {
            let e = error(Ok(vec![value("Faro"), failure(code), value("Brisa")]));
            assert_eq!(e.raw_os_error(), Some(code));
        }
    }

    #[test]
    fn commands_never_reach_the_snapshot_or_the_errors() {
        let snapshot = serde_json::to_value(capture(Ok(vec![value("Faro")])).unwrap()).unwrap();
        let revision = snapshot["entries"][0]["revision"].as_str().unwrap();
        assert_eq!(revision.len(), 16);
        assert!(revision.bytes().all(|b| b.is_ascii_hexdigit()));
        // La igualdad exacta impide que se cuele cualquier otro campo.
        let expected = serde_json::json!({
            "source": "windows-run",
            "entries": [{ "name": "Faro", "revision": revision }],
            "skipped": 0,
            "omitted": []
        });
        assert_eq!(snapshot, expected);

        let e = error(Ok(vec![value("Faro"), failure(ACCESS_DENIED)]));
        let text = format!("{e} {e:?}");
        for private in ["Ficticio", "faro.exe", "dato-privado", "Faro"] {
            assert!(!text.contains(private));
        }
    }

    #[test]
    #[ignore = "Solo en la máquina temporal de CI o con autorización local"]
    fn read_current_user() {
        assert!(read(&Session::default()).is_ok());
    }
}
