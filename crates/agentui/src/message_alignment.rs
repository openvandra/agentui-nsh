//! Alignment inherited by the immediate slots of message content.

use nsh_core::prelude::*;

use crate::ui::message::{MessageAlign, MessageMessageGroup};

#[derive(Clone, Copy)]
struct MessageAlignment(Option<Prop<MessageAlign>>);

/// MessageContent aligns its slotted children individually, leaving raw views alone.
pub fn provide_message_alignment() {
    provide_context(MessageAlignment(
        use_context::<MessageMessageGroup>().map(|g| g.align),
    ));
}

/// Consume the nearest content alignment before placing this slot's children.
pub fn take_message_alignment() -> Option<Prop<MessageAlign>> {
    let align = use_context::<MessageAlignment>()?.0?;
    provide_context(MessageAlignment(None));
    Some(align)
}
