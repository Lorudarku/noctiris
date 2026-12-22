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
    use std::os::unix::fs::symlink;
    use tempfile::tempdir;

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
}
