use std::{cell::OnceCell, marker::PhantomData};

use typewit::{TypeEq, TypeFn};

use super::super::{Decode, DecodeError, FileParams, Source};

pub struct View<'a, 'p, P: FileParams<'p>> {
    pub params: &'a P,
    pub source: &'a Source<'p>,
    pub bytes: &'a [u8],
    pub(super) body: OnceCell<Result<P::Body<'a>, DecodeError>>,
}

impl<'a, 'p: 'a, P: FileParams<'p>> View<'a, 'p, P> {
    pub fn cast<Q: FileParams<'p>>(&self, eq: TypeEq<P, Q>) -> &View<'a, 'p, Q> {
        eq.project::<AsView<'a, 'p>>().in_ref().to_right(self)
    }

    pub fn artifact(&self) -> &Result<P::Body<'a>, DecodeError> {
        self.body.get_or_init(|| P::Body::decode(self.bytes))
    }

    pub fn into_artifact(self) -> Result<P::Body<'a>, DecodeError> {
        self.body
            .into_inner()
            .unwrap_or_else(|| P::Body::decode(self.bytes))
    }
}

struct AsView<'a, 'p>(PhantomData<&'a &'p ()>);

impl<'a, 'p: 'a, P: FileParams<'p>> TypeFn<P> for AsView<'a, 'p> {
    type Output = View<'a, 'p, P>;
}
