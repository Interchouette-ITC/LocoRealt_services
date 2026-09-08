//! Product bundle registered on the Serenade application kernel.

use serenade_bundle::{BundleError, Extension, FRAMEWORK_BUNDLE};
use serenade_config::Config;
use serenade_di::ContainerBuilder;
use serenade_kernel::BundleInterface;

/// Canonical name for [`LocorealtBundle`].
pub const LOCOREALT_BUNDLE: &str = "locorealt";

/// `LocoRealt_services` application bundle (depends on [`FRAMEWORK_BUNDLE`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct LocorealtBundle;

impl BundleInterface for LocorealtBundle {
    fn name(&self) -> &'static str {
        LOCOREALT_BUNDLE
    }

    fn dependencies(&self) -> &'static [&'static str] {
        &[FRAMEWORK_BUNDLE]
    }
}

/// DI extension for the `locorealt` package key.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocorealtExtension;

impl Extension for LocorealtExtension {
    fn alias(&self) -> &'static str {
        LOCOREALT_BUNDLE
    }

    fn load(&self, config: &Config, builder: &mut ContainerBuilder) -> Result<(), BundleError> {
        config.apply_to(builder.parameters_mut());
        Ok(())
    }
}
