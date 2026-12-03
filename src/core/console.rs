use std::borrow::Cow;

use arrayvec::ArrayVec;
use serde::{Deserialize, Serialize};

pub const MAX_MESSAGES_SIZE: usize = 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Console {
    pub messages: ArrayVec<Cow<'static, str>, {MAX_MESSAGES_SIZE}>,
}

impl Default for Console {
    fn default() -> Self {
        Self {
            messages: ArrayVec::new_const(),
        }
    }
}

impl Console {
    pub fn push(&mut self, msg: impl Into<Cow<'static, str>>) {
        if self.messages.is_full() {
            self.messages.remove(0);
        }
        self.messages.push(msg.into());
    }
}
