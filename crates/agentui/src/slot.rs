//! Legacy slot names and their shared control styles.

pub use crate::message_alignment::{provide_message_alignment, take_message_alignment};
pub use shadcn_nsh::runtime::slot::inside;
use shadcn_nsh::runtime::slot::{self, StyleVariant};

/// Marks this subtree and supplies the corresponding control style when applicable.
pub fn provide(slot: &'static str) {
    slot::provide(slot);
    let variant = match slot {
        "usage-meter-footer" => StyleVariant::ButtonForeground,
        "agent-turn-footer-menu" => StyleVariant::CompactMenu,
        "composer-tools-rows" => StyleVariant::HideMenuSeparators,
        "agent-request-footer" => StyleVariant::CompactKbd,
        "agent-app-page-tabs" => StyleVariant::FlushTabsStart,
        _ => return,
    };
    slot::provide_variant(variant);
}
