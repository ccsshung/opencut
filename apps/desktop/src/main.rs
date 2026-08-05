use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{
    px, size, App, AppContext, Application, Bounds, SharedString, TitlebarOptions, WindowBounds,
    WindowOptions,
};

mod panels;
mod shell;
mod theme;

use shell::Shell;

static WINDOW_FAILED: AtomicBool = AtomicBool::new(false);

fn main() {
    #[cfg(target_os = "linux")]
    {
        let osrelease = std::fs::read_to_string("/proc/sys/kernel/osrelease");
        if let Err(error) = &osrelease {
            eprintln!("opencut: cannot read /proc/sys/kernel/osrelease, assuming not WSL: {error}");
        }

        let is_wsl =
            osrelease.is_ok_and(|release| release.to_ascii_lowercase().contains("microsoft"));
        let x11_configured =
            std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty());
        let wayland_configured =
            std::env::var_os("WAYLAND_DISPLAY").is_some_and(|display| !display.is_empty());

        if is_wsl && x11_configured && wayland_configured {
            // GPUI 0.2.2 requires xdg_wm_base v2+, while current WSLg advertises v1 and panics.
            // Safety: this is the first statement in `main`, before GPUI or anything
            // else has spawned a thread. No other thread exists yet, so keep this
            // block first if anything is added above it.
            unsafe {
                std::env::remove_var("WAYLAND_DISPLAY");
            }
        }
    }

    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(960.), px(600.)), cx);
        let window = cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("OpenCut")),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Maximized(bounds)),
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    cx.observe_window_appearance(window, |_, window, _| {
                        window.refresh();
                    })
                    .detach();

                    Shell::new(cx)
                })
            },
        );

        if let Err(error) = window {
            eprintln!("opencut: failed to open the main window: {error}");
            WINDOW_FAILED.store(true, Ordering::Relaxed);
            cx.quit();
        }
    });

    if WINDOW_FAILED.load(Ordering::Relaxed) {
        std::process::exit(1);
    }
}
