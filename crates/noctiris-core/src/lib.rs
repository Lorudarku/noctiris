//! Inventario de inicio de sesión. El contrato público excluye comandos y rutas.
#![forbid(unsafe_code)]
use serde::Serialize;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::io;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;
#[cfg(not(any(windows, target_os = "linux")))]
compile_error!("Noctiris 0.3 está orientado a Windows y Linux.");

#[derive(Default)]
pub struct Session(RandomState);

#[derive(Serialize)]
pub struct Snapshot {
    source: &'static str,
    entries: Vec<Entry>,
    skipped: usize,
}

#[derive(Serialize)]
struct Entry {
    name: String,
    revision: String,
}

impl Session {
    // Etiqueta efímera. No usar como prueba de autenticidad ni entre procesos.
    fn entry(&self, name: String, kind: &str, data: &[u8]) -> Entry {
        let revision = format!("{:016x}", self.0.hash_one((kind, data)));
        Entry { name, revision }
    }

    pub fn snapshot(&self) -> io::Result<Snapshot> {
        platform::read(self)
    }
}

impl Snapshot {
    fn new(source: &'static str) -> Self {
        Self { source, entries: Vec::new(), skipped: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_within_one_session() {
        let s = Session::default();
        let token = |kind: &str, bytes: &[u8]| s.entry("Test".into(), kind, bytes).revision;
        assert_eq!(token("sz", b"a"), token("sz", b"a"));
        assert_ne!(token("sz", b"a"), token("sz", b"b"));
        assert_ne!(token("sz", b"a"), token("expand", b"a"));
    }

    #[test]
    fn serialized_entry_never_contains_the_raw_payload() {
        let e = Session::default().entry("Mock".into(), "test", b"private-argument");
        let v = serde_json::to_value(e).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 2);
        assert_eq!(v["name"], "Mock");
        assert_eq!(v["revision"].as_str().unwrap().len(), 16);
        assert!(!v.to_string().contains("private-argument"));
    }
}
