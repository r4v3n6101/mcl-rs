use std::cell::OnceCell;

use typewit::TypeEq;

use super::super::{Artifact, Decode, DecodeResult, FileSpec};

pub struct View<'b, 'a, K: Artifact> {
    pub spec: &'b FileSpec<'a, K>,
    pub bytes: &'b [u8],
    pub(super) body: OnceCell<DecodeResult<K::Output<'b>>>,
}

impl<'b, 'a, K: Artifact> View<'b, 'a, K> {
    #[inline]
    pub fn try_as<Q: Artifact>(&self) -> Option<&View<'b, 'a, Q>> {
        typewit::type_fn! {
            struct AsView<'b, 'a: 'b>;
            impl<T: Artifact> T => View<'b, 'a, T>
        }

        TypeEq::<K, Q>::with_any()
            .map(|kwit| kwit.project::<AsView<'b, 'a>>().in_ref().to_right(self))
    }

    pub fn artifact(&self) -> &DecodeResult<K::Output<'b>> {
        self.body.get_or_init(|| K::Output::decode(self.bytes))
    }

    pub(super) fn into_artifact(self) -> DecodeResult<K::Output<'b>> {
        self.body
            .into_inner()
            .unwrap_or_else(|| K::Output::decode(self.bytes))
    }
}
