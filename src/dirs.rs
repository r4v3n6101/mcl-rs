use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Roots {
    pub root: PathBuf,
    pub game: PathBuf,
    pub assets: PathBuf,
    pub libraries: PathBuf,
    pub versions: PathBuf,
    pub runtime: PathBuf,
}
