use super::{Reason, Session, Snapshot};
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

const MAX_BYTES: u64 = 256 * 1024;
const MAX_FILES: usize = 1024;

fn directory(config: Option<PathBuf>, home: Option<PathBuf>) -> io::Result<PathBuf> {
    config.filter(|p| p.is_absolute())
        .or_else(|| home.filter(|p| p.is_absolute()).map(|p| p.join(".config")))
        .map(|p| p.join("autostart"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Sin directorio de usuario"))
}

pub(super) fn read(session: &Session) -> io::Result<Snapshot> {
    let path = directory(env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
                         env::var_os("HOME").map(PathBuf::from))?;
    collect(session, &path, open)
}

// No sigue enlaces ni se queda esperando si el archivo se sustituye por una tubería.
fn open(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
}

// Inventario de archivos del usuario. No interpreta ni ejecuta el campo Exec.
// La configuración base del usuario se considera de confianza.
// La apertura se recibe como argumento para simular fallos en las pruebas.
fn collect(
    session: &Session,
    path: &Path,
    open: impl Fn(&Path) -> io::Result<File>,
) -> io::Result<Snapshot> {
    let mut result = Snapshot::new("linux-xdg");
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(result),
        Err(e) => return Err(e),
    };
    if !meta.is_dir() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Directorio no admitido"));
    }
    for item in fs::read_dir(path)? {
        let file = item?;
        if file.path().extension() != Some(std::ffi::OsStr::new("desktop")) {
            continue;
        }
        if result.entries.len() + result.skipped >= MAX_FILES {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Demasiados archivos"));
        }
        let Ok(name) = file.file_name().into_string() else {
            result.omit(None, Reason::InvalidName);
            continue;
        };
        let kind = file.file_type()?;
        if !kind.is_file() {
            let reason = if kind.is_symlink() {
                Reason::Link
            } else {
                Reason::NotRegular
            };
            result.omit(Some(name), reason);
            continue;
        }
        let handle = match open(&file.path()) {
            Ok(handle) => handle,
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
                // Si tampoco se puede consultar, el permiso que falta es el del
                // directorio. Eso afecta a todos los archivos y es un error.
                fs::symlink_metadata(file.path())?;
                result.omit(Some(name), Reason::Denied);
                continue;
            }
            Err(e) => return Err(e),
        };
        if !handle.metadata()?.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Entrada inestable"));
        }
        let mut bytes = Vec::new();
        handle.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            result.omit(Some(name), Reason::TooLarge);
            continue;
        }
        result.entries.push(session.entry(name, "desktop", &bytes));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::process::Command;
    use tempfile::tempdir;

    fn collect(session: &Session, path: &Path) -> io::Result<Snapshot> {
        super::collect(session, path, open)
    }

    // Ordenados, porque el directorio no garantiza ningún orden.
    fn omitted(snapshot: &Snapshot) -> Vec<(Option<&str>, Reason)> {
        assert_eq!(snapshot.skipped, snapshot.omitted.len());
        let mut list: Vec<_> = snapshot
            .omitted
            .iter()
            .map(|o| (o.name.as_deref(), o.reason))
            .collect();
        list.sort_by_key(|(name, _)| *name);
        list
    }

    // Root puede leerlo todo, como en la CI de Arch. Allí los casos que dependen
    // de permisos reales no se pueden provocar y se cubren con una apertura simulada.
    fn permissions_apply(dir: &Path) -> bool {
        let probe = dir.join("permiso.txt");
        fs::write(&probe, "test").unwrap();
        fs::set_permissions(&probe, fs::Permissions::from_mode(0o000)).unwrap();
        let apply = File::open(&probe).is_err();
        fs::remove_file(&probe).unwrap();
        if !apply {
            eprintln!("Sin comprobar: este usuario puede leer cualquier archivo");
        }
        apply
    }

    fn revision<'a>(snapshot: &'a Snapshot, name: &str) -> &'a str {
        let entry = snapshot.entries.iter().find(|e| e.name == name);
        &entry.expect("La entrada no figura en la captura").revision
    }

    #[test]
    fn xdg_paths() {
        let path = directory(Some("/xdg".into()), None).unwrap();
        assert_eq!(path, Path::new("/xdg/autostart"));
        for xdg in [Some("relative".into()), Some("".into()), None] {
            let path = directory(xdg, Some("/home/demo".into())).unwrap();
            assert_eq!(path, Path::new("/home/demo/.config/autostart"));
        }
        assert!(directory(None, None).is_err());
    }

    #[test]
    fn missing_directory_is_empty_but_invalid_path_is_an_error() {
        let d = tempdir().unwrap();
        let p = d.path().join("autostart");
        let session = Session::default();
        assert!(collect(&session, &p).unwrap().entries.is_empty());
        fs::write(&p, b"file").unwrap();
        assert!(collect(&session, &p).is_err());
        let link = d.path().join("link");
        symlink(d.path(), &link).unwrap();
        assert!(collect(&session, &link).is_err());
    }

    #[test]
    fn tracks_files_and_never_opens_links() {
        let d = tempdir().unwrap();
        let p = d.path();
        fs::write(p.join("fallback.txt"), "test").unwrap();
        fs::write(p.join("Faro.desktop"), "one").unwrap();
        fs::write(p.join("faro.desktop"), "two").unwrap();
        fs::write(p.join("large.desktop"), vec![0u8; MAX_BYTES as usize + 1]).unwrap();
        symlink("missing", p.join("link.desktop")).unwrap();
        let s = Session::default();
        let a = collect(&s, p).unwrap();
        assert_eq!(a.source, "linux-xdg");
        assert_eq!(a.entries.len(), 2);
        assert_eq!(
            omitted(&a),
            [
                (Some("large.desktop"), Reason::TooLarge),
                (Some("link.desktop"), Reason::Link),
            ]
        );
        let old = a.entries.iter().find(|e| e.name == "Faro.desktop").unwrap();
        fs::write(p.join("Faro.desktop"), "changed").unwrap();
        fs::remove_file(p.join("faro.desktop")).unwrap();
        let b = collect(&s, p).unwrap();
        assert_eq!(b.entries.len(), 1);
        assert_ne!(old.revision, b.entries[0].revision);
    }

    #[test]
    fn admits_exactly_the_size_limit_and_skips_one_more_byte() {
        let d = tempdir().unwrap();
        let p = d.path();
        let mut data = vec![b'a'; MAX_BYTES as usize];
        fs::write(p.join("limite.desktop"), &data).unwrap();
        fs::write(p.join("excede.desktop"), [&data[..], b"a"].concat()).unwrap();
        let s = Session::default();
        let a = collect(&s, p).unwrap();
        assert_eq!(a.entries.len(), 1);
        assert_eq!(omitted(&a), [(Some("excede.desktop"), Reason::TooLarge)]);
        // El último byte admitido también cuenta para detectar cambios.
        *data.last_mut().unwrap() = b'b';
        fs::write(p.join("limite.desktop"), &data).unwrap();
        let b = collect(&s, p).unwrap();
        assert_ne!(
            revision(&a, "limite.desktop"),
            revision(&b, "limite.desktop")
        );
    }

    #[test]
    fn skips_and_counts_non_utf8_desktop_names() {
        let d = tempdir().unwrap();
        let p = d.path();
        for name in [&b"faro\xff.desktop"[..], b"\xfe.desktop", b"nota\xff.txt"] {
            fs::write(p.join(OsString::from_vec(name.to_vec())), "test").unwrap();
        }
        fs::write(p.join("Señal.desktop"), "test").unwrap();
        let a = collect(&Session::default(), p).unwrap();
        // Solo cuentan los nombres con extensión .desktop. El .txt queda fuera del alcance.
        assert_eq!(a.entries.len(), 1);
        assert_eq!(a.entries[0].name, "Señal.desktop");
        assert_eq!(omitted(&a), [(None, Reason::InvalidName); 2]);
    }

    #[test]
    fn hidden_entries_are_listed_without_claiming_they_run() {
        let d = tempdir().unwrap();
        let file = d.path().join("Faro.desktop");
        let text = "[Desktop Entry]\nType=Application\nName=Faro\nExec=/ficticio/faro\n";
        let s = Session::default();
        fs::write(&file, text).unwrap();
        let a = collect(&s, d.path()).unwrap();
        fs::write(&file, format!("{text}Hidden=true\n")).unwrap();
        let b = collect(&s, d.path()).unwrap();
        // Desactivar una entrada es una modificación, no una retirada ni una omisión.
        assert_eq!((b.entries.len(), b.skipped), (1, 0));
        assert_ne!(revision(&a, "Faro.desktop"), revision(&b, "Faro.desktop"));
        // El contrato solo lleva nombre y revisión, sin estado de ejecución.
        let json = serde_json::to_value(&b).unwrap();
        let expected = serde_json::json!({
            "source": "linux-xdg",
            "entries": [{ "name": "Faro.desktop", "revision": revision(&b, "Faro.desktop") }],
            "skipped": 0,
            "omitted": [],
        });
        assert_eq!(json, expected);
    }

    #[test]
    fn a_change_only_affects_the_entry_with_the_same_case() {
        let d = tempdir().unwrap();
        let p = d.path();
        fs::write(p.join("Faro.desktop"), "one").unwrap();
        fs::write(p.join("faro.desktop"), "one").unwrap();
        let s = Session::default();
        let a = collect(&s, p).unwrap();
        fs::write(p.join("faro.desktop"), "two").unwrap();
        let b = collect(&s, p).unwrap();
        assert_eq!((b.entries.len(), b.skipped), (2, 0));
        assert_eq!(revision(&a, "Faro.desktop"), revision(&b, "Faro.desktop"));
        assert_ne!(revision(&a, "faro.desktop"), revision(&b, "faro.desktop"));
    }

    #[test]
    fn skips_and_counts_directories_and_pipes() {
        let d = tempdir().unwrap();
        let p = d.path();
        fs::create_dir(p.join("carpeta.desktop")).unwrap();
        let mut mkfifo = Command::new("mkfifo");
        let status = mkfifo.arg(p.join("tuberia.desktop")).status().unwrap();
        assert!(status.success());
        fs::write(p.join("Faro.desktop"), "test").unwrap();
        let a = collect(&Session::default(), p).unwrap();
        assert_eq!(a.entries.len(), 1);
        assert_eq!(
            omitted(&a),
            [
                (Some("carpeta.desktop"), Reason::NotRegular),
                (Some("tuberia.desktop"), Reason::NotRegular),
            ]
        );
    }

    #[test]
    fn a_denied_file_is_omitted_and_the_rest_is_read() {
        let d = tempdir().unwrap();
        let p = d.path();
        for name in ["Brisa.desktop", "Cerrado.desktop", "Faro.desktop"] {
            fs::write(p.join(name), "test").unwrap();
        }
        let simulated = |file: &Path| {
            if file.ends_with("Cerrado.desktop") {
                return Err(io::Error::from_raw_os_error(libc::EACCES));
            }
            open(file)
        };
        let s = Session::default();
        let expected = [(Some("Cerrado.desktop"), Reason::Denied)];
        let a = super::collect(&s, p, simulated).unwrap();
        assert_eq!((a.entries.len(), omitted(&a)), (2, expected.to_vec()));
        if permissions_apply(p) {
            let closed = p.join("Cerrado.desktop");
            fs::set_permissions(closed, fs::Permissions::from_mode(0o000)).unwrap();
            let b = collect(&s, p).unwrap();
            assert_eq!((b.entries.len(), omitted(&b)), (2, expected.to_vec()));
        }
    }

    #[test]
    fn a_directory_without_permission_is_an_error() {
        let d = tempdir().unwrap();
        if !permissions_apply(d.path()) {
            return;
        }
        let p = d.path().join("autostart");
        fs::create_dir(&p).unwrap();
        fs::write(p.join("Faro.desktop"), "test").unwrap();
        // Con 0o400 se pueden listar los nombres, pero no abrir ningún archivo.
        for mode in [0o000, 0o400] {
            fs::set_permissions(&p, fs::Permissions::from_mode(mode)).unwrap();
            let result = collect(&Session::default(), &p);
            fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).unwrap();
            assert!(result.is_err(), "modo {mode:o}");
        }
    }

    #[test]
    fn other_open_failures_discard_the_capture() {
        let d = tempdir().unwrap();
        for name in ["Brisa.desktop", "Faro.desktop"] {
            fs::write(d.path().join(name), "test").unwrap();
        }
        for code in [libc::EIO, libc::ELOOP, libc::ENOENT] {
            let simulated = |file: &Path| {
                if file.ends_with("Faro.desktop") {
                    return Err(io::Error::from_raw_os_error(code));
                }
                open(file)
            };
            let e = super::collect(&Session::default(), d.path(), simulated);
            assert_eq!(e.err().unwrap().raw_os_error(), Some(code));
        }
    }

    #[test]
    fn omitted_files_carry_only_a_name_and_a_fixed_reason() {
        let d = tempdir().unwrap();
        let p = d.path();
        symlink("/ficticio/destino-privado", p.join("enlace.desktop")).unwrap();
        fs::create_dir(p.join("carpeta.desktop")).unwrap();
        let large = "dato-privado".repeat(MAX_BYTES as usize / 10);
        fs::write(p.join("grande.desktop"), large).unwrap();
        let invalid = OsString::from_vec(b"ilegible\xff.desktop".to_vec());
        fs::write(p.join(invalid), "test").unwrap();
        fs::write(p.join("sin-permiso.desktop"), "test").unwrap();
        let denied = |file: &Path| {
            if file.ends_with("sin-permiso.desktop") {
                return Err(io::Error::from_raw_os_error(libc::EACCES));
            }
            open(file)
        };
        let mut a = super::collect(&Session::default(), p, denied).unwrap();
        a.omitted.sort_by(|a, b| a.name.cmp(&b.name));
        // La igualdad exacta impide que se cuele una ruta, un destino o un error.
        let expected = serde_json::json!({
            "source": "linux-xdg",
            "entries": [],
            "skipped": 5,
            "omitted": [
                { "name": null, "reason": "invalid-name" },
                { "name": "carpeta.desktop", "reason": "not-regular" },
                { "name": "enlace.desktop", "reason": "link" },
                { "name": "grande.desktop", "reason": "too-large" },
                { "name": "sin-permiso.desktop", "reason": "denied" },
            ],
        });
        assert_eq!(serde_json::to_value(&a).unwrap(), expected);
    }

    #[test]
    fn accepts_the_candidate_limit_and_rejects_one_more() {
        let d = tempdir().unwrap();
        let p = d.path();
        // Los omitidos también cuentan como candidatos. El .txt no.
        symlink("ausente", p.join("enlace.desktop")).unwrap();
        fs::write(p.join("nota.txt"), "test").unwrap();
        for i in 1..MAX_FILES {
            fs::write(p.join(format!("{i}.desktop")), "test").unwrap();
        }
        let s = Session::default();
        let a = collect(&s, p).unwrap();
        assert_eq!((a.entries.len(), a.skipped), (MAX_FILES - 1, 1));
        fs::write(p.join("sobra.desktop"), "test").unwrap();
        assert!(collect(&s, p).is_err());
    }
}
