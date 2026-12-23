use super::{Session, Snapshot};
use std::env;
use std::fs::{self, OpenOptions};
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
    collect(session, &path)
}

// Inventario de archivos del usuario. No interpreta ni ejecuta el campo Exec.
// La configuración base del usuario se considera de confianza.
fn collect(session: &Session, path: &Path) -> io::Result<Snapshot> {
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
            result.skipped += 1;
            continue;
        };
        if !file.file_type()?.is_file() {
            result.skipped += 1;
            continue;
        }
        let handle = OpenOptions::new().read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(file.path())?;
        if !handle.metadata()?.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Entrada inestable"));
        }
        let mut bytes = Vec::new();
        handle.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            result.skipped += 1;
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
    use std::os::unix::fs::symlink;
    use std::process::Command;
    use tempfile::tempdir;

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
        assert_eq!((a.entries.len(), a.skipped), (2, 2));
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
        assert_eq!((a.entries.len(), a.skipped), (1, 1));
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
        assert_eq!((a.entries.len(), a.skipped), (1, 2));
        assert_eq!(a.entries[0].name, "Señal.desktop");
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
        assert_eq!((a.entries.len(), a.skipped), (1, 2));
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
