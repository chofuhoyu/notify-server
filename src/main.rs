use serde::Deserialize;
use std::env;
use std::process::Command;

#[derive(Deserialize)]
struct NotifyRequest {
    title: String,
    message: String,
    #[serde(default)]
    sound: Option<String>,
}

fn main() {
    let userprofile =
        env::var("USERPROFILE").expect("USERPROFILE not set — not running on Windows?");
    let icon = format!("{userprofile}\\.dotfiles\\icon\\claude_code.png");

    let server = tiny_http::Server::http("127.0.0.1:6960")
        .expect("Failed to bind to 127.0.0.1:6960");
    println!("notify-server listening on http://127.0.0.1:6960");
    println!("icon path: {icon}");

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

        match notify(&req, &icon) {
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

fn notify(req: &NotifyRequest, icon: &str) -> Result<(), String> {
    let title_esc = req.title.replace('\'', "''");
    let msg_esc = req.message.replace('\'', "''");
    let icon_esc = icon.replace('\'', "''");

    let mut ps_cmd = format!(
        "New-BurntToastNotification -Text '{title}', '{msg}' -AppLogo '{icon}'",
        title = title_esc,
        msg = msg_esc,
        icon = icon_esc,
    );

    if let Some(ref sound) = req.sound {
        let sound_esc = sound.replace('\'', "''");
        ps_cmd.push_str(&format!(" -Sound '{sound_esc}'"));
    }

    let output = Command::new("pwsh.exe")
        .args(&["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
        .output()
        .map_err(|e| format!("failed to spawn pwsh.exe: {e}"))?;

    if output.status.success() {
        println!("  -> sent: '{}'", req.title);
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("pwsh error: {stderr}"))
    }
}
