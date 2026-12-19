use std::{
    convert::Infallible,
    io::{Cursor, Read, Write},
};

use futures_executor::block_on;
use mcl_rs::artifact::{
    Artifact, FileSpec, Integrity, Location, PlainFile, Source,
    data::{JustFile, NativesLibrary},
    kind::ClientJarKind,
    params::ClientJarParams,
    resolver::Resolver,
    walk::{Decision, View, Visitor, Walk, Walker},
};
use url::Url;
use zip::{ZipWriter, result::ZipResult, write::SimpleFileOptions};

enum LoaderJar {}

impl PlainFile for LoaderJar {
    type Params<'p> = ClientJarParams<'p>;
}

enum Versions {}

impl Artifact for Versions {
    type Params<'p> = ();
    type Output<'b> = Vec<&'b str>;
    type Config<'a> = ();
    type Dependency<'a> = FileSpec<'a, LoaderJar>;

    fn provides<'a>(
        versions: &'a Self::Output<'_>,
        _: &'a Self::Params<'_>,
        _: Self::Config<'a>,
    ) -> impl Iterator<Item = Self::Dependency<'a>> + 'a {
        versions.iter().map(|version| FileSpec {
            source: remote(&format!("https://example.invalid/{version}.jar")),
            params: ClientJarParams { version },
        })
    }
}

fn remote(url: &str) -> Source<'static> {
    Source {
        location: Location::Remote(Url::parse(url).unwrap().into()),
        integrity: Integrity::default(),
    }
}

struct Files;

impl Resolver for Files {
    type Storage = Vec<u8>;
    type Error = Infallible;

    async fn resolve<K: Artifact>(&self, spec: &FileSpec<'_, K>) -> Result<Vec<u8>, Self::Error> {
        if spec.try_as::<Versions>().is_some() {
            return Ok(br#"["1.0", "2.0"]"#.to_vec());
        }

        assert_eq!(spec.try_as::<LoaderJar>().unwrap().params.version, "2.0");
        Ok(vec![0xff; 8])
    }
}

struct Config;

impl From<&Config> for () {
    fn from(_: &Config) {}
}

struct JarSize(usize);

impl Visitor for JarSize {
    fn knock<K: Artifact>(&mut self, spec: &FileSpec<'_, K>) -> bool {
        spec.try_as::<LoaderJar>()
            .is_none_or(|jar| jar.params.version == "2.0")
    }

    fn visit<K: Artifact>(&mut self, view: &View<'_, '_, K>) -> Decision {
        if let Some(jar) = view.try_as::<LoaderJar>() {
            // Both JAR kinds share their parameter and body types.
            assert!(view.try_as::<ClientJarKind>().is_none());
            assert_eq!(jar.spec.params.version, "2.0");
            assert!(matches!(jar.artifact(), Ok(JustFile)));
            self.0 += jar.bytes.len();
        }
        Decision::Continue
    }
}

#[test]
fn walks_external_artifact_and_filters_plain_files_before_resolving() {
    let root = FileSpec::<Versions> {
        source: remote("https://example.invalid/versions.json"),
        params: (),
    };
    let mut size = JarSize(0);
    block_on(root.walk(&mut Walker {
        resolver: &Files,
        config: &Config,
        visitor: &mut size,
    }))
    .unwrap();
    assert_eq!(size.0, 8);
}

#[test]
fn reads_native_entries_with_utf8_names() -> ZipResult<()> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    zip.start_file("λ.so", options)?;
    zip.write_all(&[1])?;
    zip.start_file("café.dll", options)?;
    zip.write_all(&[2])?;
    let bytes = zip.finish()?.into_inner();

    let library = NativesLibrary::new(&bytes)?;
    let mut files = Vec::new();
    for mut entry in library.entries() {
        let mut data = [0];
        entry.reader()?.read_exact(&mut data)?;
        files.push((entry.name(), data[0]));
    }

    assert_eq!(files, [("λ.so", 1), ("café.dll", 2)]);
    Ok(())
}

#[test]
#[should_panic(expected = "Utf8Error")]
fn panics_on_non_utf8_native_entry_name() {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().name(b"caf\x82.dll");
    zip.start_file_with_options(options).unwrap();
    let bytes = zip.finish().unwrap().into_inner();

    let library = NativesLibrary::new(&bytes).unwrap();
    let _ = library.entries().next();
}
