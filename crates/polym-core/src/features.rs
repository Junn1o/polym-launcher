use std::sync::Mutex;

use crate::tools::FeaturesView;

pub const LAUNCHER_TOML_ENV: &str = "POLYM_LAUNCHER_TOML";

pub trait FeatureSource: Send + Sync {
    fn approve_pending(&self) -> bool;
}

pub struct DefaultFeatures;

impl FeatureSource for DefaultFeatures {
    fn approve_pending(&self) -> bool {
        true
    }
}

// The `[features]` of the last valid launcher.toml, updated by the tool panel task. Every flag stays on until a
// config turns it off.
pub struct SharedFeatures(Mutex<FeaturesView>);

impl Default for SharedFeatures {
    fn default() -> Self {
        Self(Mutex::new(FeaturesView::ALL_ON))
    }
}

impl SharedFeatures {
    pub fn get(&self) -> FeaturesView {
        *self.0.lock().unwrap()
    }

    // Returns whether anything changed.
    pub fn set(&self, f: FeaturesView) -> bool {
        let mut cur = self.0.lock().unwrap();
        let changed = *cur != f;
        *cur = f;
        changed
    }
}

impl FeatureSource for SharedFeatures {
    fn approve_pending(&self) -> bool {
        self.get().approve_pending
    }
}
