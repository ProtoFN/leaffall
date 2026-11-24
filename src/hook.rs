use std::sync::Mutex;

use crate::ShutdownStage;

type Hook = Box<dyn FnOnce() + Send>;

impl ShutdownStage {
    /// Add hook to invoke on stage completion.
    ///
    /// # Examples
    ///
    /// ```
    /// SHUTDOWN.add_hook(Box::new(|| {
    ///     assert_eq!(SHUTDOWN.is_complete(), true);
    /// }));
    /// ```
    pub fn add_hook(&self, hook: Hook) {
        let mut hooks = self.hook.hooks.lock().unwrap();

        if self.is_complete() {
            drop(hooks);

            hook();

            return;
        }

        hooks.push(hook);
    }
}

pub struct ShutdownStageHook {
    hooks: Mutex<Vec<Hook>>,
}

impl ShutdownStageHook {
    pub const fn new() -> Self {
        Self {
            hooks: Mutex::new(Vec::new()),
        }
    }

    pub fn shutdown(&self) {
        let mut hooks_guard = self.hooks.lock().unwrap();

        let hooks = std::mem::replace(&mut *hooks_guard, Vec::new());

        for hook in hooks {
            hook();
        }
    }
}
