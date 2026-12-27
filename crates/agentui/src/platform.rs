//! The platform's idiom as the app's JS sees it (tools/tsx2rs rules.md
//! 11.1, "The idiom JS sees"): nsh's `idiom()` and `is_desktop()`, unless
//! a part was told otherwise from JS. A test's module stand-in
//! (`modules: { nsh: { platform } }`) reaches the app's JS alone, so a
//! headless iOS engine 820 points wide stays a phone to Rust while the
//! test's JS sees a tablet; a TSX face passes the idiom it sees on, the
//! part gives it to what it holds ([`see_idiom`]), and they read it here.
//! Generated modules import these in place of the prelude's; the ones that lay
//! out the app's shell import [`shell`]'s `idiom()`, which follows the window.

use nsh_core::{element::Idiom, prelude::*};

/// The idiom JS sees, given to a part's subtree.
#[derive(Clone, Copy)]
struct SeenIdiom(Idiom);

/// The kind of device: the one JS sees where a part gave it
/// ([`see_idiom`]), else nsh's.
pub fn idiom() -> Idiom {
    use_context::<SeenIdiom>().map_or_else(nsh_core::prelude::idiom, |s| s.0)
}

/// Whether it is a desktop: by the idiom JS sees ([`see_idiom`]), else nsh's.
pub fn is_desktop() -> bool {
    match use_context::<SeenIdiom>() {
        Some(s) => s.0 == Idiom::Desktop,
        None => nsh_core::prelude::is_desktop(),
    }
}

/// The idiom the app's shell lays out for: the sidebar, the header, the main
/// area. What a finger or a popup needs stays [`idiom`]'s.
pub mod shell {
    use nsh_core::{
        element::Idiom,
        platform::{Os, SizeClass},
        prelude::*,
    };

    /// Where agentui's layout is no longer a phone's (`useIsMobile`), in points.
    const WIDE: f32 = 640.0;

    /// [`super::idiom`], but a tablet's while an iPhone's window is as roomy
    /// as one: a foldable's inner screen, regular both ways. An iPhone on
    /// its side is compact in height and stays a phone. Reactive: the screen
    /// changes as the phone opens, closes and turns.
    pub fn idiom() -> Idiom {
        let device = super::idiom();
        if device == Idiom::Phone
            && os() == Os::Ios
            && window().width.0 >= WIDE
            && horizontal_size_class() == SizeClass::Regular
            && vertical_size_class() == SizeClass::Regular
        {
            Idiom::Pad
        } else {
            device
        }
    }
}

/// Gives the idiom the app's JS sees (`platform.idiom`: `"phone"`, `"pad"`,
/// `"desktop"`) to what is made below the caller, where it differs from
/// nsh's; an unknown name changes nothing.
pub fn see_idiom(name: &str) {
    let idiom = match name {
        "phone" => Idiom::Phone,
        "pad" => Idiom::Pad,
        "desktop" => Idiom::Desktop,
        _ => return,
    };
    if nsh_core::prelude::idiom() != idiom {
        provide_context(SeenIdiom(idiom));
    }
}
