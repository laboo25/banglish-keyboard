pub mod bangla_engine;
pub mod layout_registry;
pub mod state_store;
pub mod theme_registry;

use bangla_engine::BanglaEngine;
use layout_registry::LayoutRegistry;
use state_store::PersistedState;
use theme_registry::ThemeRegistry;

/// Central registry unifying layouts, themes, Bangla engine, and persisted user state.
pub struct AppRegistry {
    pub layouts: LayoutRegistry,
    pub themes: ThemeRegistry,
    pub engine: BanglaEngine,
    pub state: PersistedState,
}

impl AppRegistry {
    pub fn bootstrap() -> Self {
        let themes = ThemeRegistry::with_defaults();
        let state = PersistedState::load(&themes);
        let mut engine = BanglaEngine::new();
        engine.restore_recent(state.recent_words.clone());
        Self {
            layouts: LayoutRegistry::with_defaults(),
            themes,
            engine,
            state,
        }
    }

    pub fn persist_state(&mut self) {
        self.state.recent_words = self.engine.export_recent();
        self.state.save();
    }
}
