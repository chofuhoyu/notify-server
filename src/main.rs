use clap::Parser;
use serde::Deserialize;
use std::env;
use std::sync::Mutex;
use winrt_toast_reborn::content::image::ImagePlacement;
use winrt_toast_reborn::{Image, Text, Toast, ToastDuration, ToastManager};

/// HTTP server that shows Windows desktop notifications via BurntToast.
/// Intended to receive requests from WSL2 when binfmt interop is broken.
#[derive(Parser)]
#[command(name = "notify-server", version)]
struct Cli {
    /// Listen address (IPv4 only, localhost recommended)
    #[arg(short = 'l', long, default_value = "127.0.0.1:6960")]
    listen: String,

    /// Path to the notification icon (.png), defaults to
    /// %USERPROFILE%\.dotfiles\icon\claude_code.png
    #[arg(short = 'p', long, verbatim_doc_comment)]
    icon: Option<String>,
}

#[derive(Deserialize)]
struct NotifyRequest {
    title: String,
    message: String,
    #[serde(default)]
    sound: Option<String>,
}

fn main() {
    let cli = Cli::parse();

    let icon = cli.icon.unwrap_or_else(|| {
        let up = env::var("USERPROFILE").expect("USERPROFILE not set — not running on Windows?");
        format!("{up}\\.dotfiles\\icon\\claude_code.png")
    });

    let manager = Mutex::new(ToastManager::new(ToastManager::POWERSHELL_AUM_ID));

    let server =
        tiny_http::Server::http(&cli.listen).expect("Failed to bind — port already in use?");
    println!("notify-server v{}", env!("CARGO_PKG_VERSION"));
    println!("listening on http://{}", cli.listen);
    println!("icon: {icon}");

    for mut request in server.incoming_requests() {
        if request.url() != "/notify" || request.method() != &tiny_http::Method::Post {
            let resp = tiny_http::Response::empty(tiny_http::StatusCode(405));
            let _ = request.respond(resp);
            continue;
        }

        let mut body = String::new();
        if request.as_reader().read_to_string(&mut body).is_err() {
            respond(request, 400, r#"{"status":"error","message":"bad request body"}"#);
            continue;
        }

        let req: NotifyRequest = match serde_json::from_str(&body) {
            Ok(r) => r,
            Err(e) => {
                let msg = format!(r#"{{"status":"error","message":"{}"}}"#, e);
                respond(request, 400, &msg);
                continue;
            }
        };

        match notify(&manager, &req, &icon) {
            Ok(()) => respond(request, 200, r#"{"status":"ok"}"#),
            Err(e) => {
                let msg = format!(r#"{{"status":"error","message":"{}"}}"#, e);
                respond(request, 500, &msg);
            }
        }
    }
}

fn respond(request: tiny_http::Request, status: u16, body: &str) {
    let header: tiny_http::Header =
        "Content-Type: application/json; charset=utf-8".parse().unwrap();
    let resp = tiny_http::Response::from_string(body)
        .with_status_code(status)
        .with_header(header);
    let _ = request.respond(resp);
}

fn notify(manager: &Mutex<ToastManager>, req: &NotifyRequest, icon: &str) -> Result<(), String> {
    let image = Image::new_local(icon)
        .map_err(|e| format!("failed to load icon: {e}"))?
        .with_placement(ImagePlacement::AppLogoOverride);

    let mut toast = Toast::new();
    toast
        .text1(&req.title)
        .text2(Text::new(&req.message))
        .image(2, image)
        .duration(ToastDuration::Short);

    manager
        .lock()
        .map_err(|e| format!("lock error: {e}"))?
        .show(&toast)
        .map_err(|e| format!("failed to show toast: {e}"))?;

    println!("  -> sent: '{}'", req.title);
    Ok(())
}
