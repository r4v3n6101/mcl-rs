use super::{
    super::{Artifact, FileSpec, data::JvmPath},
    View,
};

pub trait Visitor {
    fn knock<K: Artifact>(&mut self, _spec: &FileSpec<'_, K>) -> bool {
        true
    }

    fn visit<K: Artifact>(&mut self, view: &View<'_, '_, K>) -> Decision;

    fn directory(&mut self, _path: &JvmPath<'_>) {}

    fn symlink(&mut self, _path: &JvmPath<'_>, _target: &str) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Continue,
    Stop,
}
