use std::{borrow::Cow, collections::HashMap};

use url::Url;

use super::data::OsSelector;

pub trait GlobalConfig<'a>:
    Copy + Into<VersionInfoConfig<'a>> + Into<AssetIndexConfig<'a>> + Into<JvmInfoConfig> + Into<()>
{
}

/// Assets from [`super::data::AssetIndex`].
pub struct AssetIndexConfig<'c> {
    /// Base [`Url`] for downloading of assets.
    pub origin: &'c Url,
}

/// Main data from [`super::data::VersionInfo`].
pub struct VersionInfoConfig<'c> {
    /// Features for selecting sub-artifacts.
    /// Primarily helpful in libraries extracting.
    pub params: &'c HashMap<Cow<'static, str>, bool>,
    /// Desired OS-es to acquire artifacts for.
    pub os_selector: OsSelector,
}

/// Whether compress JVM files or not
pub struct JvmInfoConfig {
    pub prefer_compressed: bool,
}
