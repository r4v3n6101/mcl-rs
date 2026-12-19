use std::borrow::Cow;

pub use mojang::*;
pub use other::*;

mod mojang;
mod other;

#[derive(Debug, Clone)]
pub struct JvmPath<'a> {
    pub platform: &'a str,
    pub component: &'a str,
    pub path: Cow<'a, str>,
}
