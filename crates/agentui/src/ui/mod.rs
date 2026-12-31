//! The ui layer (TSX `agentui-nsh/ui`): each control wraps the `nsh_base`
//! element that owns its behavior, drawn with agentui's tokens.
//!
//! Its constructors share names with nsh's primitives (`ui::text()` is
//! agentui's `Text`, `nsh_core::prelude::text(..)` a bare text), so import
//! the module, not its items: `use agentui::ui;` then `ui::button()`.

pub use shadcn_nsh::ui::*;

pub mod attachment;
pub mod bubble;
pub mod code_block;
pub mod code_chunks;
pub mod follow_end;
pub mod marker;
pub mod message;
pub mod message_scroller;
pub mod questionnaire;
pub mod trace;

pub use attachment::*;
pub use bubble::*;
pub use code_block::*;
pub use code_chunks::*;
pub use follow_end::*;
pub use marker::*;
pub use message::*;
pub use message_scroller::*;
pub use questionnaire::*;
pub use trace::*;
