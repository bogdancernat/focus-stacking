//! Laying out the panels and the viewer each frame, and acting on what the user did
//! in them.

use eframe::egui;

use super::StackerApp;
use crate::ui;
use crate::ui::glass::{Glass, PlacedImage};
use crate::ui::image_pile::PileAction;
use crate::ui::inspector::Inspector;
use crate::view_mode::{ViewChoice, ViewerLayout};

impl StackerApp {
    /// Shows the panels as glass and the viewer between them, and handles what the user
    /// did in them. Returns the image the viewer placed on the canvas.
    pub(super) fn show_panels(
        &mut self,
        ui: &mut egui::Ui,
        glass: &mut Glass,
    ) -> Option<PlacedImage> {
        // The side panels run the window's full height; the filmstrip sits between them.
        let library_action = ui::library::show(ui, glass, &self.library());
        let inspector = Inspector {
            footer: self.inspector_footer(),
            details: self.selection_details(),
            unused_frames: self.unused_included_frames().len(),
        };
        let inspector_action =
            ui::inspector::show(ui, glass, &mut self.settings, &mut self.output, &inspector);
        // The grid takes the filmstrip's place.
        let filmstrip_action = match self.layout {
            ViewerLayout::Image => ui::filmstrip::show(ui, glass, self.filmstrip().as_ref()),
            ViewerLayout::Grid => None,
        };
        // A copy, because the result view borrows the whole app.
        let mut viewport = self.viewport;
        let result = self.result_view();
        let viewer = ui::viewer::show(
            ui,
            glass,
            // Built again: the inspector above edits the app's settings in between.
            &self.library(),
            ViewChoice {
                mode: self.view,
                look: self.look,
                layout: self.layout,
                tile_size: self.tile_size,
            },
            result,
            &mut viewport,
            self.gpu_name(),
        );
        self.viewport = viewport;
        let toast_action = ui::toast::show(ui.ctx(), glass, viewer.area, &self.messages());

        self.follow_canvas_gesture(viewer.gesture);
        if let Some(action) = viewer.retouch {
            self.handle_retouch_action(action, ui.ctx());
        }
        match viewer.pile {
            Some(PileAction::Stack) => self.start_stacking(ui.ctx()),
            Some(PileAction::Delete) => self.delete_selected(ui.ctx()),
            None => {}
        }
        if let Some(look) = viewer.look {
            self.look = look;
        }
        if let Some(layout) = viewer.layout {
            self.layout = layout;
        }
        if let Some(tile_size) = viewer.tile_size {
            self.tile_size = tile_size;
        }
        if let Some(action) = toast_action {
            self.handle_toast_action(action);
        }
        if let Some(action) = filmstrip_action {
            self.handle_filmstrip_action(action, ui.ctx());
        }
        for action in [library_action, viewer.grid_action].into_iter().flatten() {
            self.handle_library_action(action, ui.ctx());
        }
        if let Some(action) = inspector_action {
            self.handle_inspector_action(action, ui.ctx());
        }
        viewer.image
    }
}
