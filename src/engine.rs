//! Embedded WebView2 host. Never launches a browser executable.
use std::{env, fs, path::PathBuf};
use winit::window::Window;
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder};

pub const HOME: &str = "https://music.youtube.com/";

pub struct Engine {
    // Drop the view before its context.
    view: WebView,
    _context: WebContext,
}

fn profile_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let root = env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    let dir = PathBuf::from(root).join("YouTubeMusicRust").join("WebView2");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

// Only Google/YouTube HTTPS top-level destinations. Subresources are
// loaded normally by the engine (including Google media CDNs).
fn allowed_navigation(url: &str) -> bool {
    let Ok(uri) = url.parse::<wry::http::Uri>() else { return false; };
    if uri.scheme_str() != Some("https") { return false; }
    let Some(host) = uri.host() else { return false; };
    let host = host.to_ascii_lowercase();
    host == "youtube.com" || host.ends_with(".youtube.com")
        || host == "google.com" || host.ends_with(".google.com")
}

impl Engine {
    pub fn new(window: &Window) -> Result<Self, Box<dyn std::error::Error>> {
        let mut context = WebContext::new(Some(profile_dir()?));
        let view = WebViewBuilder::new_with_web_context(&mut context)
            .with_url(HOME)
            .with_background_color((0, 0, 0, 255))
            .with_autoplay(true)
            .with_navigation_handler(|url| allowed_navigation(&url))
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .build(window)?;
        Ok(Self { view, _context: context })
    }

    pub fn focus(&self) {
        let _ = self.view.focus();
    }
}

#[cfg(test)]
mod tests {
    use super::allowed_navigation;

    #[test]
    fn navigation_policy() {
        assert!(allowed_navigation("https://music.youtube.com/"));
        assert!(allowed_navigation("https://accounts.google.com/"));
        assert!(!allowed_navigation("http://music.youtube.com/"));
        assert!(!allowed_navigation("https://youtube.com.example.org/"));
        assert!(!allowed_navigation("https://evilgoogle.com/"));
        assert!(!allowed_navigation("file:///C:/Windows/"));
    }
}
