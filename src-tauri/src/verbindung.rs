//! Der einzige Weg der App ins Netz (0.5.0, Schritt 1). Jede Verbindung zu
//! Server oder GitHub entsteht aus einem Agenten von hier.
//!
//! In der Testversion führt dieser Weg nirgendwohin: Statt der üblichen Teile
//! bekommt der Agent welche, die weder einen Namen nachschlagen noch eine
//! Verbindung öffnen können. Das entscheidet sich beim Bauen und lässt sich
//! in der fertigen App nicht umschalten.

use ureq::Agent;
use ureq::config::Config;

#[cfg(not(feature = "testversion"))]
pub(crate) fn agent(einstellung: Config) -> Agent {
    einstellung.new_agent()
}

#[cfg(feature = "testversion")]
pub(crate) fn agent(einstellung: Config) -> Agent {
    Agent::with_parts(einstellung, zu::Nirgendwohin, zu::Nirgendwohin)
}

#[cfg(feature = "testversion")]
mod zu {
    use ureq::Error;
    use ureq::config::Config;
    use ureq::http::Uri;
    use ureq::unversioned::resolver::{ResolvedSocketAddrs, Resolver};
    use ureq::unversioned::transport::{ConnectionDetails, Connector, NextTimeout};

    #[derive(Debug)]
    pub(super) struct Nirgendwohin;

    fn nein() -> Error {
        Error::Other("Die Testversion verbindet sich mit niemandem.".into())
    }

    impl Resolver for Nirgendwohin {
        fn resolve(&self, _: &Uri, _: &Config, _: NextTimeout) -> Result<ResolvedSocketAddrs, Error> {
            Err(nein())
        }
    }

    impl Connector for Nirgendwohin {
        type Out = ();
        fn connect(&self, _: &ConnectionDetails, _: Option<()>) -> Result<Option<()>, Error> {
            Err(nein())
        }
    }
}

#[cfg(test)]
mod tests {
    /// Eine neue Verbindung an diesem Weg vorbei wäre auch in der
    /// Testversion offen. Das fällt hier auf.
    #[test]
    fn niemand_verbindet_sich_an_dieser_stelle_vorbei() {
        let huelle = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut ordner = vec![huelle.join("src"), huelle.join("../kern/src")];
        let (mut funde, mut gelesen) = (Vec::new(), 0);
        while let Some(o) = ordner.pop() {
            for e in std::fs::read_dir(o).unwrap().flatten() {
                let (pfad, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
                if pfad.is_dir() {
                    ordner.push(pfad);
                } else if name.ends_with(".rs") && name != "verbindung.rs" && name != "tests.rs" && !name.ends_with("_tests.rs") {
                    gelesen += 1;
                    let text = std::fs::read_to_string(&pfad).unwrap();
                    let ohne_tests = text.split("#[cfg(test)]\nmod ").next().unwrap().split("#[cfg(test)]\r\nmod ").next().unwrap();
                    for wort in ["new_agent(", "new_with_defaults", "with_parts(", "ureq::get", "ureq::post", "ureq::run", "TcpStream", "UdpSocket", "ToSocketAddrs", "reqwest"] {
                        if ohne_tests.contains(wort) {
                            funde.push(format!("{name}: {wort}"));
                        }
                    }
                }
            }
        }
        assert!(gelesen > 60, "die Quelltexte wurden gefunden");
        assert!(funde.is_empty(), "{funde:?}");
    }
}
