pub const APP_NAME: &str = "CoDEV META";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_AUTHOR: &str = "Metamorphosis Dev";
pub const BANNER_PATH: &str = "assets/banner.txt";

pub struct AppConfig {
    pub show_banner: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self { show_banner: true }
    }
}
