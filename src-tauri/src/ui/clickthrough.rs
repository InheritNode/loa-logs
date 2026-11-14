use tauri::WebviewWindow;

/// Makes a window ignore (or accept) mouse input.
///
/// On Linux we don't use tauri's `set_ignore_cursor_events`. tao applies it by
/// writing an input shape straight onto the underlying `GdkWindow`, but GTK owns
/// that shape and rewrites it whenever it recomputes the window's input region
/// (resize, CSD/shadow updates, ...). On Wayland that happens almost immediately,
/// so click-through never sticks.
///
/// Setting the shape on the `GtkWidget` instead stores it with GTK itself, which
/// then merges it into every recomputed input region, so it persists.
pub fn set_window_clickthrough(window: &WebviewWindow, ignore: bool) -> tauri::Result<()> {
    #[cfg(target_os = "linux")]
    {
        let window_ = window.clone();
        window.run_on_main_thread(move || {
            use gtk::prelude::*;

            let gtk_window = match window_.gtk_window() {
                Ok(w) => w,
                Err(err) => {
                    log::warn!("failed to get gtk window for clickthrough: {err}");
                    return;
                }
            };

            if ignore {
                // an empty region means no part of the window receives input
                let region = gtk::cairo::Region::create();
                gtk_window.input_shape_combine_region(Some(&region));
            } else {
                gtk_window.input_shape_combine_region(None);
            }
            // on wayland the new input region is only sent with the next painted frame
            gtk_window.queue_draw();
        })
    }

    #[cfg(not(target_os = "linux"))]
    window.set_ignore_cursor_events(ignore)
}
