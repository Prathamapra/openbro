#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

use std::cell::RefCell;
use std::rc::Rc;

use base64::Engine as _;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use wry::{PageLoadEvent, WebView, WebViewBuilder};

const HOME_URL: &str = "https://duckduckgo.com/";
const TOOLBAR_HEIGHT: i32 = 52;
const LOGO_PNG: &[u8] = include_bytes!("../../../assets/openbro-logo.png");
const CHROME_TEMPLATE: &str = include_str!("chrome.html");

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "lowercase")]
enum ChromeCommand {
    Navigate { url: String },
    Back,
    Forward,
    Reload,
    Home,
}

#[derive(Debug)]
enum UserEvent {
    Chrome(ChromeCommand),
    PageUrlChanged(String),
    PageTitleChanged(String),
    BlockedTracker,
}

fn resolve_input(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return HOME_URL.to_string();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    if trimmed.contains('.') && !trimmed.contains(' ') {
        return format!("https://{trimmed}");
    }
    let encoded = utf8_percent_encode(trimmed, NON_ALPHANUMERIC).to_string();
    format!("https://duckduckgo.com/?q={encoded}")
}

fn build_chrome_html() -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(LOGO_PNG);
    let data_url = format!("data:image/png;base64,{b64}");
    CHROME_TEMPLATE.replace("{{LOGO_DATA_URL}}", &data_url)
}

fn update_chrome_url(chrome: &WebView, url: &str) {
    if let Ok(json) = serde_json::to_string(url) {
        let _ = chrome.evaluate_script(&format!("window.__openbroSetUrl && window.__openbroSetUrl({json});"));
    }
}

fn update_chrome_shield(chrome: &WebView, blocked: u64, stripped: u64) {
    let _ = chrome.evaluate_script(&format!(
        "window.__openbroSetShield && window.__openbroSetShield({blocked}, {stripped});"
    ));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("openbro")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(480.0, 360.0))
        .build(&event_loop)?;

    let current_url = Rc::new(RefCell::new(HOME_URL.to_string()));
    let blocked_count = Rc::new(RefCell::new(0u64));
    let stripped_count = Rc::new(RefCell::new(0u64));

    let chrome_html = build_chrome_html();
    let ipc_proxy = proxy.clone();
    let chrome_builder = WebViewBuilder::new()
        .with_html(chrome_html)
        .with_ipc_handler(move |req| {
            if let Ok(cmd) = serde_json::from_str::<ChromeCommand>(req.body()) {
                let _ = ipc_proxy.send_event(UserEvent::Chrome(cmd));
            }
        });

    let nav_current = Rc::clone(&current_url);
    let nav_proxy = proxy.clone();
    let load_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let content_builder = WebViewBuilder::new()
        .with_url(HOME_URL)
        .with_navigation_handler(move |target_url| {
            let page_url = nav_current.borrow().clone();
            if openbro_core::should_block_host(&target_url, &page_url) {
                let _ = nav_proxy.send_event(UserEvent::BlockedTracker);
                return false;
            }
            true
        })
        .with_on_page_load_handler(move |event, url| {
            if matches!(event, PageLoadEvent::Started | PageLoadEvent::Finished) {
                let _ = load_proxy.send_event(UserEvent::PageUrlChanged(url));
            }
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(UserEvent::PageTitleChanged(title));
        });

    #[cfg(target_os = "linux")]
    let (chrome_view, content_view) = {
        use gtk::prelude::*;
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;

        let vbox = window.default_vbox().expect("GTK default vbox unavailable");
        let top_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        top_box.set_size_request(-1, TOOLBAR_HEIGHT);
        let body_box = gtk::Box::new(gtk::Orientation::Vertical, 0);

        // Remove default packing ambiguity by stacking top bar (fixed height) over content.
        vbox.pack_start(&top_box, false, true, 0);
        vbox.pack_start(&body_box, true, true, 0);

        let chrome = chrome_builder.build_gtk(&top_box)?;
        let content = content_builder.build_gtk(&body_box)?;

        top_box.show_all();
        body_box.show_all();
        vbox.show_all();
        (chrome, content)
    };

    #[cfg(not(target_os = "linux"))]
    let (chrome_view, content_view) = {
        use tao::dpi::{PhysicalPosition, PhysicalSize};
        use wry::Rect;

        let scale = window.scale_factor();
        let bar_h = (TOOLBAR_HEIGHT as f64 * scale).round() as u32;
        let size = window.inner_size();
        let w = size.width.max(1);
        let h = size.height.saturating_sub(bar_h).max(1);

        let chrome = chrome_builder
            .with_bounds(Rect {
                position: PhysicalPosition::new(0, 0).into(),
                size: PhysicalSize::new(w, bar_h).into(),
            })
            .build_as_child(&window)?;

        let content = content_builder
            .with_bounds(Rect {
                position: PhysicalPosition::new(0, bar_h as i32).into(),
                size: PhysicalSize::new(w, h).into(),
            })
            .build_as_child(&window)?;

        (chrome, content)
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,

            #[cfg(not(target_os = "linux"))]
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                use tao::dpi::{PhysicalPosition, PhysicalSize};
                use wry::Rect;

                let scale = window.scale_factor();
                let bar_h = (TOOLBAR_HEIGHT as f64 * scale).round() as u32;
                let w = new_size.width.max(1);
                let h = new_size.height.saturating_sub(bar_h).max(1);

                let _ = chrome_view.set_bounds(Rect {
                    position: PhysicalPosition::new(0, 0).into(),
                    size: PhysicalSize::new(w, bar_h).into(),
                });
                let _ = content_view.set_bounds(Rect {
                    position: PhysicalPosition::new(0, bar_h as i32).into(),
                    size: PhysicalSize::new(w, h).into(),
                });
            }

            Event::UserEvent(user_event) => match user_event {
                UserEvent::Chrome(cmd) => match cmd {
                    ChromeCommand::Navigate { url } => {
                        let resolved = resolve_input(&url);
                        let cleaned = openbro_core::strip_tracking_params(&resolved);
                        if cleaned != resolved {
                            *stripped_count.borrow_mut() += 1;
                            update_chrome_shield(
                                &chrome_view,
                                *blocked_count.borrow(),
                                *stripped_count.borrow(),
                            );
                        }
                        *current_url.borrow_mut() = cleaned.clone();
                        update_chrome_url(&chrome_view, &cleaned);
                        let _ = content_view.load_url(&cleaned);
                    }
                    ChromeCommand::Back => {
                        let _ = content_view.evaluate_script("window.history.back();");
                    }
                    ChromeCommand::Forward => {
                        let _ = content_view.evaluate_script("window.history.forward();");
                    }
                    ChromeCommand::Reload => {
                        let _ = content_view.evaluate_script("window.location.reload();");
                    }
                    ChromeCommand::Home => {
                        *current_url.borrow_mut() = HOME_URL.to_string();
                        update_chrome_url(&chrome_view, HOME_URL);
                        let _ = content_view.load_url(HOME_URL);
                    }
                },
                UserEvent::PageUrlChanged(url) => {
                    *current_url.borrow_mut() = url.clone();
                    update_chrome_url(&chrome_view, &url);
                }
                UserEvent::PageTitleChanged(title) => {
                    let clean = title.trim();
                    if clean.is_empty() {
                        window.set_title("openbro");
                    } else {
                        window.set_title(&format!("{clean} — openbro"));
                    }
                }
                UserEvent::BlockedTracker => {
                    *blocked_count.borrow_mut() += 1;
                    update_chrome_shield(
                        &chrome_view,
                        *blocked_count.borrow(),
                        *stripped_count.borrow(),
                    );
                }
            },

            _ => {}
        }
    });
}
