pub trait FeatureSource: Send + Sync {
    fn approve_pending(&self) -> bool;
}

pub struct DefaultFeatures;

impl FeatureSource for DefaultFeatures {
    fn approve_pending(&self) -> bool {
        true
    }
}
