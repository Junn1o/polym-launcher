use polym_core::features::{FeatureSource, SharedFeatures};
use polym_core::tools::FeaturesView;

#[test]
fn everything_is_on_until_a_config_says_otherwise() {
    let f = SharedFeatures::default();
    assert!(f.approve_pending());
    assert_eq!(f.get(), FeaturesView::ALL_ON);
}

#[test]
fn set_replaces_the_flags() {
    let f = SharedFeatures::default();
    let off = FeaturesView { approve_pending: false, ..FeaturesView::ALL_ON };
    assert!(f.set(off), "đổi thì trả true");
    assert!(!f.approve_pending());
    assert!(!f.set(off), "không đổi thì trả false");
    assert!(f.set(FeaturesView::ALL_ON));
    assert!(f.approve_pending());
}
