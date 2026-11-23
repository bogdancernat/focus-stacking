//! Exporting the selected stacks' results from the app: one into a file the user
//! names, or several into a folder the user picks.

use std::path::Path;

use eframe::egui;
use egui_phosphor::regular as icons;

use super::StackerApp;
use crate::display_text::display_name;
use crate::excluded_frames;
use crate::export::{Export, ExportItem, ExportTarget, ExportTo, SavedFile};
use crate::export_name::export_file_name;
use crate::finder::FinderItem;
use crate::output_folder;
use crate::ui::action_row::{Availability, Offer, RowAction};

impl StackerApp {
    /// The Export action, once a selected stack has a result.
    pub(super) fn export_offer(&self) -> Option<Offer> {
        let count = self.stacks_to_export().len();
        if count == 0 {
            return None;
        }
        let several = self.several_stacks_selected();
        let (label, availability) = match &self.export {
            Some(export) => (
                saving_label(export),
                Availability::Unavailable("Results are being saved"),
            ),
            None if several => (export_label(count), Availability::Ready),
            None => ("Export…".to_owned(), Availability::Ready),
        };
        let hint = if several {
            "Save each selected stack's result as a 16-bit TIFF, in a folder you pick. \
            TIFFs are saved neutral, as the viewer's As Exported shows."
        } else {
            "Save the result as a 16-bit TIFF, named after the stack. \
            It is saved neutral, as the viewer's As Exported shows."
        };
        Some(Offer {
            action: RowAction::Export,
            glyph: icons::EXPORT,
            label,
            hint: hint.to_owned(),
            availability,
        })
    }

    /// Asks where to save the selected results, then writes them in the background.
    pub(super) fn start_export(&mut self, egui_ctx: &egui::Context) {
        if self.export.is_some() {
            return;
        }
        let stacks = self.stacks_to_export();
        let items = if self.several_stacks_selected() {
            self.items_in_picked_folder(&stacks)
        } else {
            stacks
                .first()
                .and_then(|&stack| self.item_in_picked_file(stack))
        };
        let Some(items) = items else {
            return;
        };
        let skipped = self.target_stacks().len() - items.len();
        match Export::start(items, self.cache.clone(), egui_ctx) {
            Ok(export) => {
                self.show_notice(starting_notice(export.count, skipped));
                self.export = Some(export);
            }
            Err(error) => self.show_error(&error),
        }
    }

    /// Reports the export's outcome once every file is written.
    pub(super) fn poll_export(&mut self) {
        let Some(export) = &mut self.export else {
            return;
        };
        let Some(result) = export.poll() else {
            return;
        };
        self.export = None;
        match result {
            Ok(saved) => {
                self.record_exports(&saved);
                let paths: Vec<&Path> = saved.iter().map(|file| file.path.as_path()).collect();
                match FinderItem::of_saved(&paths) {
                    Some(item) => self.show_finder_notice(saved_notice(&saved), item),
                    None => self.show_notice(saved_notice(&saved)),
                }
            }
            Err(error) => self.show_error(&error),
        }
    }

    /// The selected stacks that have a result, which Export saves.
    fn stacks_to_export(&self) -> Vec<usize> {
        self.target_stacks()
            .into_iter()
            .filter(|&stack| self.results.get(stack).is_some())
            .collect()
    }

    /// Asks for one file to save the result of `stack` in. `None` if the user cancels.
    fn item_in_picked_file(&self, stack: usize) -> Option<Vec<ExportItem>> {
        let folder = self.folder.as_ref()?;
        let frames = folder.scanned()?.groups.stacks.get(stack)?;
        let file_name = export_file_name(frames, self.stack_name(stack));
        let start = self.output.dialog_start(&folder.path);
        let path = output_folder::pick_file(start, &file_name)?;
        let item = self.export_item(stack, ExportTarget::File(path))?;
        Some(vec![item])
    }

    /// Asks for one folder to save the results of `stacks` in, each named after its
    /// stack. `None` if the user cancels.
    fn items_in_picked_folder(&self, stacks: &[usize]) -> Option<Vec<ExportItem>> {
        let folder = self.folder.as_ref()?;
        let scanned = folder.scanned()?;
        let output = output_folder::pick_folder(self.output.dialog_start(&folder.path))?;
        let items = stacks.iter().filter_map(|&stack| {
            let frames = scanned.groups.stacks.get(stack)?;
            let to = ExportTo {
                folder: output.clone(),
                file_name: export_file_name(frames, self.stack_name(stack)),
            };
            self.export_item(stack, ExportTarget::InFolder(to))
        });
        Some(items.collect())
    }

    /// The result of `stack`, to save at `to`, if it has one.
    fn export_item(&self, stack: usize, to: ExportTarget) -> Option<ExportItem> {
        let result = self.results.get(stack)?;
        let frames = self.folder.as_ref()?.scanned()?.groups.stacks.get(stack)?;
        // The metadata comes from the reference frame of the frames that were stacked.
        let stacked = excluded_frames::subset(frames, &result.stacked_frames);
        Some(ExportItem {
            key: self.stack_key(stack),
            stored: result.stored.clone(),
            // A few short strings, so cloning them for the export thread is cheap.
            capture: stacked.reference_frame().map(|frame| frame.info.clone()),
            to,
        })
    }
}

/// "Export Selected (3)…", counting the selected stacks that have a result.
fn export_label(count: usize) -> String {
    format!("Export Selected ({count})…")
}

/// "Saving…", or "Saving 2 of 5…" when there are several.
fn saving_label(export: &Export) -> String {
    match export.progress() {
        Some(progress) if export.count > 1 => {
            format!("Saving {} of {}…", progress.completed + 1, export.count)
        }
        _ => "Saving…".to_owned(),
    }
}

fn starting_notice(count: usize, skipped: usize) -> String {
    let saving = match count {
        1 => "Saving 1 TIFF…".to_owned(),
        _ => format!("Saving {count} TIFFs…"),
    };
    match skipped {
        0 => saving,
        1 => format!("{saving} 1 stack has no result, so it is skipped"),
        _ => format!("{saving} {skipped} stacks have no result, so they are skipped"),
    }
}

fn saved_notice(saved: &[SavedFile]) -> String {
    match saved {
        [file] => format!("Saved {}", display_name(&file.path)),
        _ => format!("Saved {} TIFFs", saved.len()),
    }
}
