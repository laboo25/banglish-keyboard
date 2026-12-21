pub mod bangla_engine;
pub mod bangla_phonetic;
#[cfg(test)]
pub mod layout_registry;
pub mod state_store;
pub mod theme_registry;
pub mod word_dict;

use bangla_engine::BanglaEngine;
use state_store::PersistedState;
use theme_registry::ThemeRegistry;

/// Central registry unifying themes, Bangla engine, and persisted user state.
pub struct AppRegistry {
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
        engine.restore_user_dict(state.user_dict.clone());
        Self {
            themes,
            engine,
            state,
        }
    }

    pub fn persist_state(&mut self) {
        self.state.recent_words = self.engine.export_recent();
        self.state.user_dict = self.engine.export_user_dict();
        self.state.save();
    }
}
