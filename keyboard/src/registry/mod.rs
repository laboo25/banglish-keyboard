pub mod bangla_engine;
pub mod layout_registry;
pub mod theme_registry;

use bangla_engine::BanglaEngine;
use layout_registry::LayoutRegistry;
use theme_registry::ThemeRegistry;

/// Central registry unifying layouts, themes, and the Bangla input engine.
pub struct AppRegistry {
    pub layouts: LayoutRegistry,
    pub themes: ThemeRegistry,
    pub engine: BanglaEngine,
}

impl AppRegistry {
    pub fn bootstrap() -> Self {
        Self {
            layouts: LayoutRegistry::with_defaults(),
            themes: ThemeRegistry::with_defaults(),
            engine: BanglaEngine::new(),
        }
    }
}
