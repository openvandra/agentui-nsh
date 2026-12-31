//! The app shell's runtime, written by hand: what agentui's AgentApp computes from the DOM's widths
//! (its layout's arithmetic, pure and tested here) and the rail bar's fit
//! from its items' measured widths. The components that call it are
//! crate::components::agent_app and agent_app_rail.

pub mod fold;
pub mod layout;
pub mod rail_fit;
pub mod sidebar_rows;
pub mod text_cut;

pub use shadcn_nsh::runtime::{motion, navigation_menu, sidebar_rail, toast};
