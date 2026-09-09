//! Application kernel for `LocoRealt_services` on [Serenade](https://github.com/Interchouette-ITC/Serenade).
//!
//! Boots a Serenade [`App`] with [`FrameworkBundle`] and [`LocorealtBundle`], then
//! builds the DI container from `config/packages`.

mod bundle;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serenade_bundle::{BundleError, FrameworkBundle, FrameworkExtension, build_container};
use serenade_config::Config;
use serenade_di::Container;
use serenade_kernel::{App, Application, Environment, KernelPhase};
use serenade_translation::{TranslationBundle, TranslationExtension};

pub use bundle::{LOCOREALT_BUNDLE, LocorealtBundle, LocorealtExtension};

/// Diagnostics marker before [`boot_kernel`] succeeds in this process.
pub const SERENADE_KERNEL_PENDING: &str = "serenade-pending";

/// Diagnostics marker after a successful [`boot_kernel`] in this process.
pub const SERENADE_KERNEL_BOOTED: &str = "serenade";

static KERNEL_STATUS: OnceLock<&'static str> = OnceLock::new();

/// Relative packages directory under the product root.
pub const PACKAGES_DIR: &str = "config/packages";

/// Relative message catalogue directory under the product root.
pub const TRANSLATIONS_DIR: &str = "translations";

/// Environment variable for `APP_ENV` (Serenade habit).
pub const APP_ENV: &str = "APP_ENV";

/// Booted Serenade application plus compiled DI container.
pub struct LocorealtKernel {
    app: App,
    config: Config,
    container: Container,
}

impl LocorealtKernel {
    /// Active Serenade environment.
    #[must_use]
    pub fn environment(&self) -> &Environment {
        self.app.kernel().environment()
    }

    /// Registered bundle names in dependency order.
    #[must_use]
    pub fn bundle_names(&self) -> Vec<&'static str> {
        self.app.kernel().bundle_names()
    }

    /// Kernel lifecycle phase.
    #[must_use]
    pub fn phase(&self) -> KernelPhase {
        self.app.kernel().phase()
    }

    /// Merged root config snapshot.
    #[must_use]
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// Compiled DI container.
    #[must_use]
    pub const fn container(&self) -> &Container {
        &self.container
    }

    /// Shuts the Serenade application down.
    ///
    /// # Errors
    ///
    /// Propagates Serenade kernel shutdown failures as [`BundleError`].
    pub fn shutdown(mut self) -> Result<(), BundleError> {
        self.app.shutdown()?;
        Ok(())
    }
}

/// Returns the kernel integration status for health and diagnostics surfaces.
///
/// Starts as [`SERENADE_KERNEL_PENDING`] until [`boot_kernel`] succeeds once in
/// this process, then [`SERENADE_KERNEL_BOOTED`].
#[must_use]
pub fn kernel_status() -> &'static str {
    KERNEL_STATUS
        .get()
        .copied()
        .unwrap_or(SERENADE_KERNEL_PENDING)
}

/// Boots Serenade (`FrameworkBundle` + [`LocorealtBundle`]) and builds the DI container.
///
/// Loads dotenv files under `product_root`, reads `config/packages`, and marks
/// [`kernel_status`] as booted on success.
///
/// # Errors
///
/// Returns [`BundleError`] when environment parsing, dotenv, bundle registration,
/// boot, or container compile fails.
pub fn boot_kernel(product_root: &Path) -> Result<LocorealtKernel, BundleError> {
    let env_name = std::env::var(APP_ENV).unwrap_or_else(|_| "dev".to_owned());
    let environment =
        Environment::from_name(&env_name).map_err(|error| BundleError::Extension {
            alias: LOCOREALT_BUNDLE,
            message: error.to_string(),
        })?;

    serenade_config::load_dotenv(product_root, environment.as_str()).map_err(|error| {
        BundleError::Extension {
            alias: LOCOREALT_BUNDLE,
            message: error.to_string(),
        }
    })?;

    let mut app = App::new(environment.clone());
    app.register_bundle(LocorealtBundle)?;
    app.register_bundle(FrameworkBundle)?;
    app.register_bundle(TranslationBundle)?;
    app.boot()?;

    let packages = packages_dir(product_root);
    let translations_dir = product_root.join(TRANSLATIONS_DIR);
    let translation_extension = TranslationExtension::new().with_paths(vec![translations_dir]);
    let (config, container) = build_container(
        Some(packages.as_path()),
        environment.as_str(),
        &[
            &FrameworkExtension,
            &LocorealtExtension,
            &translation_extension,
        ],
    )?;

    let _ = KERNEL_STATUS.set(SERENADE_KERNEL_BOOTED);

    Ok(LocorealtKernel {
        app,
        config,
        container,
    })
}

/// `product_root/config/packages`.
#[must_use]
pub fn packages_dir(product_root: &Path) -> PathBuf {
    product_root.join(PACKAGES_DIR)
}

/// Ensures framework and locorealt packages exist under `product_root` (tests).
///
/// # Errors
///
/// Returns [`std::io::Error`] when directories or files cannot be created.
pub fn ensure_default_packages(product_root: &Path) -> std::io::Result<()> {
    let packages = packages_dir(product_root);
    std::fs::create_dir_all(&packages)?;
    let framework = packages.join("framework.toml");
    if !framework.is_file() {
        std::fs::write(&framework, "[framework]\nsecret = \"change-me\"\n")?;
    }
    let locorealt = packages.join("locorealt.toml");
    if !locorealt.is_file() {
        std::fs::write(&locorealt, "[locorealt]\nname = \"LocoRealt_services\"\n")?;
    }
    let translation = packages.join("translation.toml");
    if !translation.is_file() {
        std::fs::write(
            &translation,
            "[translation]\ndefault_locale = \"ru\"\nfallbacks = [\"ru\"]\npaths = []\n",
        )?;
    }
    let translations = product_root.join(TRANSLATIONS_DIR);
    std::fs::create_dir_all(&translations)?;
    let stub = translations.join("shop.ru.toml");
    if !stub.is_file() {
        std::fs::write(&stub, "brand = \"LocoRealt\"\n")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serenade_bundle::FRAMEWORK_BUNDLE;
    use std::sync::Mutex;

    static APP_ENV_LOCK: Mutex<()> = Mutex::new(());

    fn tempfile_dir(label: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("locorealt-kernel-{}-{}", label, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn boot_kernel_registers_framework_and_locorealt() {
        let _guard = APP_ENV_LOCK.lock().expect("lock");
        // SAFETY: clear leftover APP_ENV from other tests in this process.
        unsafe {
            std::env::remove_var(APP_ENV);
        }
        let dir = tempfile_dir("boot");
        ensure_default_packages(&dir).expect("packages");
        let kernel = boot_kernel(&dir).expect("boot");
        assert_eq!(kernel.phase(), KernelPhase::Booted);
        assert_eq!(kernel.environment().as_str(), "dev");
        let names = kernel.bundle_names();
        assert!(names.contains(&FRAMEWORK_BUNDLE));
        assert!(names.contains(&LOCOREALT_BUNDLE));
        assert!(kernel.config().parameters().contains_key("locorealt.name"));
        assert_eq!(kernel_status(), SERENADE_KERNEL_BOOTED);
        kernel.shutdown().expect("shutdown");
    }

    #[test]
    fn ensure_default_packages_is_idempotent() {
        let dir = tempfile_dir("packages");
        ensure_default_packages(&dir).expect("first");
        ensure_default_packages(&dir).expect("second");
        assert!(packages_dir(&dir).join("framework.toml").is_file());
        assert!(packages_dir(&dir).join("locorealt.toml").is_file());
    }
}
