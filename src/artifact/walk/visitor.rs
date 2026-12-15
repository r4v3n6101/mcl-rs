use super::{
    super::{FileParams, FileSpec, data::JvmPath},
    View,
};

pub trait Visitor {
    fn knock<'p, P: FileParams<'p>>(&mut self, _spec: &FileSpec<'p, P>) -> bool {
        true
    }

    fn visit<'p, P: FileParams<'p>>(&mut self, view: &View<'_, 'p, P>) -> Decision;

    fn directory(&mut self, _path: &JvmPath<'_>) {}

    fn symlink(&mut self, _path: &JvmPath<'_>, _target: &str) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Continue,
    Stop,
}
