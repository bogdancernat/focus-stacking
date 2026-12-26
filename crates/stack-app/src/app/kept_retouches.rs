//! Keeping retouches: saving them beside their result, bringing its thumbnails up to
//! date, and asking before they are lost.

use std::time::Instant;

use anyhow::Context as _;
use eframe::egui;
use stack_core::CacheKey;

use super::StackerApp;
use crate::confirmation::{self, Confirmation};
use crate::retouch_session::RetouchSession;
use crate::shown_result::ResultLoad;
use crate::stack_result::StoredResult;

/// A retouched result being read back to make its thumbnails again.
pub struct RetouchedRefresh {
    key: CacheKey,
    load: ResultLoad,
}

impl StackerApp {
    /// Saves the retouches made so far. Call after every stroke and step.
    pub(super) fn save_retouches(&mut self) {
        let Some(session) = &mut self.retouch else {
            return;
        };
        let Some(retouches) = session.retouches() else {
            return;
        };
        let started = Instant::now();
        // On the UI thread, so that no stroke is lost when the app quits right after it:
        // a typical retouch is a few megabytes, written in milliseconds.
        let saved = self
            .cache
            .store_retouches(session.key, retouches)
            .context("cannot save the retouches");
        session.changed = true;
        match saved {
            Ok(()) => tracing::debug!("Saved the retouches in {:.0?}", started.elapsed()),
            Err(error) => self.show_error(&error),
        }
        if let Some(stack) = self.selected_stack() {
            self.mark_export_stale(stack);
        }
    }

    /// Starts making the thumbnails of the result that `session` retouched again.
    pub(super) fn refresh_retouched(&mut self, session: RetouchSession, egui_ctx: &egui::Context) {
        let key = session.key;
        let load = ResultLoad::start(
            session.stack,
            StoredResult::Cached(key),
            session.display,
            self.cache.clone(),
            egui_ctx,
        );
        match load {
            Ok(load) => self
                .retouched_refreshes
                .push(RetouchedRefresh { key, load }),
            Err(error) => self.show_error(&error),
        }
    }

    /// Picks up the refreshed thumbnails of retouched results. Call once per frame.
    pub(super) fn poll_retouched_refreshes(&mut self, egui_ctx: &egui::Context) {
        let mut finished = Vec::new();
        self.retouched_refreshes
            .retain_mut(|refresh| match refresh.load.poll() {
                Some(outcome) => {
                    finished.push((refresh.key, outcome));
                    false
                }
                None => true,
            });
        for (key, outcome) in finished {
            let previews = match outcome {
                Ok(previews) => previews,
                Err(error) => {
                    self.show_error(&error.context("cannot refresh the retouched result"));
                    continue;
                }
            };
            if let Some(folder) = &mut self.folder {
                folder.result_thumbnails.forget(key);
            }
            // While it is retouched again, what is shown is newer than this.
            let shown = self
                .selected_stack()
                .filter(|&stack| self.retouch.is_none() && self.results.shown(stack).is_some())
                .filter(|&stack| self.stack_key(stack) == Some(key));
            if let Some(stack) = shown {
                self.results.show(stack, previews, egui_ctx);
            }
        }
    }

    /// Asks whether to go on if that loses the retouches of any of `stacks`.
    /// `confirm_button` names what goes on.
    pub(super) fn confirm_losing_retouches(
        &self,
        stacks: &[usize],
        confirm_button: &str,
    ) -> Confirmation {
        let retouched: Vec<String> = stacks
            .iter()
            .filter(|&&stack| {
                self.results.get(stack).is_some_and(
                    |result| matches!(result.stored, StoredResult::Cached(key) if self.cache.is_retouched(key)),
                )
            })
            .map(|stack| format!("Stack {}", stack + 1))
            .collect();
        if retouched.is_empty() {
            return Confirmation::Confirmed;
        }
        confirmation::confirm(
            &format!("Discard the retouches of {}?", retouched.join(", ")),
            "They were painted on the current result, and can't be brought back.",
            confirm_button,
        )
    }
}
