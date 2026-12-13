use std::{borrow::Cow, collections::HashMap};

use url::Url;

use super::mojang::OsSelector;

pub trait GlobalConfig<'a>:
    Copy + Into<VersionInfoConfig<'a>> + Into<AssetIndexConfig<'a>> + Into<JvmInfoConfig> + Into<()>
{
}

/// Assets from [`super::mojang::AssetIndex`].
pub struct AssetIndexConfig<'cfg> {
    /// Base [`Url`] for downloading of assets.
    pub origin: &'cfg Url,
}

/// Main data from the [`super::mojang::VersionInfo`].
pub struct VersionInfoConfig<'cfg> {
    /// Features for selecting sub-artifacts.
    /// Primarily helpful in libraries extracting.
    pub params: &'cfg HashMap<Cow<'static, str>, bool>,
    /// Desired OS-es to acquire artifacts for.
    pub os_selector: OsSelector,
}

/// Whether compress JVM files or not
pub struct JvmInfoConfig {
    pub prefer_compressed: bool,
}
