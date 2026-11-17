//! The names the user gives stacks, shown in the library and used for exported files.

use anyhow::anyhow;

use super::StackerApp;
use crate::display_text::stack_title;

impl StackerApp {
    /// The name the user gave the stack at `stack`, if any.
    pub(super) fn stack_name(&self, stack: usize) -> Option<&str> {
        let key = self.folder.as_ref()?.scanned()?.key(stack)?;
        self.stack_names.get(key)
    }

    /// Names the stack at `stack` `name`. A blank name, or its number's own title
    /// such as "Stack 3", takes the name away.
    pub(super) fn rename_stack(&mut self, stack: usize, name: &str) {
        let number = stack + 1;
        let key = self
            .folder
            .as_ref()
            .and_then(|folder| folder.scanned()?.key(stack));
        let Some(key) = key else {
            let error = anyhow!("cannot name Stack {number}: its files can't be read");
            self.show_error(&error);
            return;
        };
        let unnamed = stack_title(number, None);
        let name = if name.trim() == unnamed { "" } else { name };
        self.stack_names.set(key, name);
        match self.stack_names.get(key) {
            Some(name) => tracing::info!("Named Stack {number} \"{name}\""),
            None => tracing::info!("Stack {number} has no name"),
        }
    }
}
