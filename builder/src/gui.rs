//! Native GTK 3 interface and background build progress.
use std::{
    ffi::{c_char, c_void, CStr, CString},
    ptr,
    sync::mpsc::{self, Receiver},
    time::Duration,
};
type W = *mut c_void;
unsafe extern "C" {
    fn gtk_init_check(argc: W, argv: W) -> i32;
    fn gtk_main();
    fn gtk_settings_get_default() -> W;
    fn g_object_set(object: W, first: *const c_char, ...);
    fn gtk_widget_get_style_context(w: W) -> W;
    fn gtk_style_context_add_class(w: W, c: *const c_char);
    fn gtk_text_buffer_get_end_iter(w: W, i: W);
    fn gtk_text_buffer_place_cursor(w: W, i: W);
    fn gtk_text_buffer_get_insert(w: W) -> W;
    fn gtk_text_view_scroll_mark_onscreen(w: W, m: W);
    fn gtk_main_quit();
    fn gtk_window_new(t: i32) -> W;
    fn gtk_window_set_title(w: W, t: *const c_char);
    fn gtk_window_set_default_size(w: W, x: i32, y: i32);
    fn gtk_window_set_position(w: W, p: i32);
    fn gtk_window_set_icon_from_file(w: W, p: *const c_char, e: W) -> i32;
    fn gtk_header_bar_new() -> W;
    fn gtk_header_bar_set_title(w: W, t: *const c_char);
    fn gtk_header_bar_set_show_close_button(w: W, b: i32);
    fn gtk_window_set_titlebar(w: W, b: W);
    fn gtk_box_new(o: i32, s: i32) -> W;
    fn gtk_box_pack_start(w: W, c: W, e: i32, f: i32, p: u32);
    fn gtk_container_add(w: W, c: W);
    fn gtk_container_set_border_width(w: W, b: u32);
    fn gtk_label_new(t: *const c_char) -> W;
    fn gtk_file_chooser_button_new(t: *const c_char, a: i32) -> W;
    fn gtk_file_chooser_get_filename(w: W) -> *mut c_char;
    fn gtk_file_chooser_set_current_folder(w: W, p: *const c_char) -> i32;
    fn gtk_file_filter_new() -> W;
    fn gtk_file_filter_set_name(w: W, p: *const c_char);
    fn gtk_file_filter_add_pattern(w: W, p: *const c_char);
    fn gtk_file_chooser_add_filter(w: W, f: W);
    fn gtk_scrolled_window_new(a: W, b: W) -> W;
    fn gtk_text_view_new() -> W;
    fn pango_font_description_from_string(s: *const c_char) -> W;
    fn pango_font_description_free(d: W);
    fn gtk_widget_override_font(w: W, d: W);
    fn gtk_text_view_set_editable(w: W, b: i32);
    fn gtk_text_view_set_cursor_visible(w: W, b: i32);
    fn gtk_text_view_set_wrap_mode(w: W, m: i32);
    fn gtk_text_view_get_buffer(w: W) -> W;
    fn gtk_text_buffer_set_text(w: W, p: *const c_char, n: i32);
    fn gtk_text_buffer_insert_at_cursor(w: W, p: *const c_char, n: i32);
    fn gtk_progress_bar_new() -> W;
    fn gtk_progress_bar_pulse(w: W);
    fn gtk_progress_bar_set_fraction(w: W, f: f64);
    fn gtk_button_new_with_label(p: *const c_char) -> W;
    fn gtk_button_set_label(w: W, p: *const c_char);
    fn gtk_widget_set_sensitive(w: W, b: i32);
    fn gtk_widget_set_size_request(w: W, x: i32, y: i32);
    fn gtk_widget_show_all(w: W);
    fn gtk_message_dialog_new(w: W, f: i32, t: i32, b: i32, format: *const c_char, ...) -> W;
    fn gtk_message_dialog_format_secondary_text(w: W, f: *const c_char, ...);
    fn gtk_dialog_run(w: W) -> i32;
    fn gtk_widget_destroy(w: W);
    fn g_signal_connect_data(
        w: W,
        s: *const c_char,
        callback: unsafe extern "C" fn(),
        data: W,
        destroy: W,
        flags: i32,
    ) -> u64;
    fn g_timeout_add(ms: u32, callback: unsafe extern "C" fn(W) -> i32, data: W) -> u32;
    fn g_source_remove(id: u32) -> i32;
    fn g_free(p: W);
    fn g_set_prgname(s: *const c_char);
}
fn c(s: &str) -> CString {
    CString::new(s.replace('\0', "�")).unwrap()
}
struct Ui {
    text: W,
    window: W,
    chooser: W,
    button: W,
    buffer: W,
    progress: W,
    timer: u32,
    rx: Option<Receiver<Event>>,
    worker: Option<std::thread::JoinHandle<()>>,
}
enum Event {
    Log(String),
    Done(Result<(), String>),
}
unsafe fn dialog(ui: &Ui, error: bool, message: &str) {
    unsafe {
        let d = gtk_message_dialog_new(
            ui.window,
            0,
            if error { 3 } else { 0 },
            1,
            c("%s").as_ptr(),
            c(if error { "Error" } else { "Success" }).as_ptr(),
        );
        gtk_message_dialog_format_secondary_text(d, c("%s").as_ptr(), c(message).as_ptr());
        gtk_dialog_run(d);
        gtk_widget_destroy(d);
    }
}
unsafe extern "C" fn destroy(_: W, _: W) {
    unsafe {
        gtk_main_quit();
    }
}
unsafe extern "C" fn clicked(_: W, data: W) {
    unsafe {
        let ui = &mut *(data as *mut Ui);
        if ui.rx.is_some() {
            return;
        }
        let p = gtk_file_chooser_get_filename(ui.chooser);
        if p.is_null() {
            dialog(ui, true, "Please select a base font file.");
            return;
        }
        let base =
            std::path::PathBuf::from(std::ffi::OsStr::from_bytes(CStr::from_ptr(p).to_bytes()));
        g_free(p.cast());
        let emoji = super::assets().join("NotoEmoji.ttf");
        if !emoji.exists() {
            dialog(ui, true, "Emoji font asset is missing.");
            return;
        }
        let output = match super::output_path(&base) {
            Ok(p) => p,
            Err(e) => {
                dialog(ui, true, &e.to_string());
                return;
            }
        };
        let message = format!("Target Output Path: {}\n", output.display());
        gtk_text_buffer_set_text(ui.buffer, c(&message).as_ptr(), -1);
        scroll_end(ui);
        gtk_widget_set_sensitive(ui.button, 0);
        gtk_widget_set_sensitive(ui.chooser, 0);
        gtk_button_set_label(ui.button, c("Building...").as_ptr());
        let (tx, rx) = mpsc::channel();
        ui.rx = Some(rx);
        ui.timer = g_timeout_add(Duration::from_millis(100).as_millis() as u32, tick, data);
        ui.worker = Some(std::thread::spawn(move || {
            let result = std::panic::catch_unwind(|| {
                winemoji::processor::build_winemoji(&base, &emoji, &output, |s| {
                    let _ = tx.send(Event::Log(s.into()));
                })
            })
            .map_err(|_| "Font processing panicked".to_owned())
            .and_then(|r| r.map_err(|e| e.to_string()));
            let _ = tx.send(Event::Done(result));
        }));
    }
}
use std::os::unix::ffi::OsStrExt;
unsafe extern "C" fn tick(data: W) -> i32 {
    unsafe {
        let ui = &mut *(data as *mut Ui);
        if ui.rx.is_some() {
            gtk_progress_bar_pulse(ui.progress);
        }
        while let Some(e) = ui.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            match e {
                Event::Log(s) => {
                    append_log(ui, &s);
                    scroll_end(ui);
                }
                Event::Done(r) => {
                    ui.rx = None;
                    ui.timer = 0;
                    if let Some(worker) = ui.worker.take() {
                        let _ = worker.join();
                    }
                    gtk_widget_set_sensitive(ui.button, 1);
                    gtk_widget_set_sensitive(ui.chooser, 1);
                    gtk_button_set_label(ui.button, c("Build Winemoji").as_ptr());
                    gtk_progress_bar_set_fraction(ui.progress, if r.is_ok() { 1. } else { 0. });
                    match r {
                        Ok(()) => dialog(ui, false, "Winemoji built successfully!"),
                        Err(e) => {
                            append_log(ui, &format!("ERROR: {e}"));
                            scroll_end(ui);
                            dialog(
                                ui,
                                true,
                                "An error occurred during build. Check the log for details.",
                            );
                        }
                    }
                    return 0;
                }
            }
        }
        1
    }
}
unsafe fn append_log(ui: &Ui, message: &str) {
    unsafe {
        gtk_text_buffer_insert_at_cursor(ui.buffer, c(&format!("{message}\n")).as_ptr(), -1);
    }
}
unsafe fn scroll_end(ui: &Ui) {
    unsafe {
        let mut iter = [0usize; 16];
        gtk_text_buffer_get_end_iter(ui.buffer, iter.as_mut_ptr().cast());
        gtk_text_buffer_place_cursor(ui.buffer, iter.as_mut_ptr().cast());
        gtk_text_view_scroll_mark_onscreen(ui.text, gtk_text_buffer_get_insert(ui.buffer));
    }
}
pub fn run() {
    unsafe {
        if gtk_init_check(ptr::null_mut(), ptr::null_mut()) == 0 {
            eprintln!("Cannot open GTK display");
            std::process::exit(1);
        }
        g_set_prgname(c("winemoji").as_ptr());
        let settings = gtk_settings_get_default();
        if let Ok(theme) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "gtk-theme"])
            .output()
        {
            let name = String::from_utf8_lossy(&theme.stdout)
                .trim()
                .trim_matches('\'')
                .to_owned();
            if theme.status.success() && !name.is_empty() {
                g_object_set(
                    settings,
                    c("gtk-theme-name").as_ptr(),
                    c(&name).as_ptr(),
                    ptr::null::<c_char>(),
                );
            }
        }
        if let Ok(color) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
        {
            if String::from_utf8_lossy(&color.stdout).contains("prefer-dark") {
                g_object_set(
                    settings,
                    c("gtk-application-prefer-dark-theme").as_ptr(),
                    1i32,
                    ptr::null::<c_char>(),
                );
            }
        }

        let window = gtk_window_new(0);
        gtk_window_set_title(window, c("Winemoji").as_ptr());
        gtk_window_set_default_size(window, 600, 480);
        gtk_window_set_position(window, 1);
        gtk_window_set_icon_from_file(
            window,
            c(&super::assets().join("logo.png").to_string_lossy()).as_ptr(),
            ptr::null_mut(),
        );
        let header = gtk_header_bar_new();
        gtk_header_bar_set_title(header, c("Winemoji").as_ptr());
        gtk_header_bar_set_show_close_button(header, 1);
        gtk_window_set_titlebar(window, header);
        let box_ = gtk_box_new(1, 15);
        gtk_container_set_border_width(box_, 20);
        gtk_container_add(window, box_);
        gtk_box_pack_start(
            box_,
            gtk_label_new(c("Automated Font Subsetting & Emoji Patching").as_ptr()),
            0,
            0,
            0,
        );
        let row = gtk_box_new(0, 10);
        gtk_box_pack_start(row, gtk_label_new(c("Base Font:").as_ptr()), 0, 0, 0);
        let chooser = gtk_file_chooser_button_new(c("Select Base Font").as_ptr(), 0);
        let folder = if std::path::Path::new("/usr/local/share/fonts").exists() {
            "/usr/local/share/fonts".into()
        } else {
            format!(
                "{}/.local/share/fonts",
                std::env::var("HOME").unwrap_or_default()
            )
        };
        gtk_file_chooser_set_current_folder(chooser, c(&folder).as_ptr());
        let filter = gtk_file_filter_new();
        gtk_file_filter_set_name(filter, c("Fonts").as_ptr());
        for pattern in ["*.ttf", "*.otf"] {
            gtk_file_filter_add_pattern(filter, c(pattern).as_ptr());
        }
        gtk_file_chooser_add_filter(chooser, filter);
        gtk_box_pack_start(row, chooser, 1, 1, 0);
        gtk_box_pack_start(box_, row, 0, 0, 0);
        let scroll = gtk_scrolled_window_new(ptr::null_mut(), ptr::null_mut());
        let text = gtk_text_view_new();
        let description = pango_font_description_from_string(c("Ubuntu Mono 11").as_ptr());
        gtk_widget_override_font(text, description);
        pango_font_description_free(description);
        gtk_text_view_set_editable(text, 0);
        gtk_text_view_set_cursor_visible(text, 0);
        gtk_text_view_set_wrap_mode(text, 2);
        let buffer = gtk_text_view_get_buffer(text);
        gtk_text_buffer_set_text(buffer, c("Ready to build...\n").as_ptr(), -1);
        gtk_container_add(scroll, text);
        gtk_box_pack_start(box_, scroll, 1, 1, 0);
        let progress = gtk_progress_bar_new();
        gtk_box_pack_start(box_, progress, 0, 0, 0);
        let button = gtk_button_new_with_label(c("Build Winemoji").as_ptr());
        gtk_style_context_add_class(
            gtk_widget_get_style_context(button),
            c("suggested-action").as_ptr(),
        );
        gtk_widget_set_size_request(button, -1, 50);
        gtk_box_pack_start(box_, button, 0, 0, 0);
        let data = Box::into_raw(Box::new(Ui {
            text,
            window,
            chooser,
            button,
            buffer,
            progress,
            timer: 0,
            rx: None,
            worker: None,
        }))
        .cast();
        g_signal_connect_data(
            window,
            c("destroy").as_ptr(),
            std::mem::transmute::<unsafe extern "C" fn(W, W), unsafe extern "C" fn()>(destroy),
            data,
            ptr::null_mut(),
            0,
        );
        g_signal_connect_data(
            button,
            c("clicked").as_ptr(),
            std::mem::transmute::<unsafe extern "C" fn(W, W), unsafe extern "C" fn()>(clicked),
            data,
            ptr::null_mut(),
            0,
        );
        gtk_widget_show_all(window);
        gtk_main();
        let ui = Box::from_raw(data as *mut Ui);
        if ui.timer != 0 {
            g_source_remove(ui.timer);
        }
        if let Some(worker) = ui.worker {
            let _ = worker.join();
        }
    }
}
