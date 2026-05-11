use std::env;
use std::process::Command;

fn main() {
    let userprofile = env::var("USERPROFILE").expect("USERPROFILE not set");
    let icon = format!("{userprofile}\\.dotfiles\\icon\\claude_code.png");

    println!("=== BurntToast 通知测试 ===\n");
    println!("USERPROFILE: {userprofile}");
    println!("icon:        {icon}\n");

    // 1. 模拟 Stop hook
    println!("[1/2] 模拟 Stop hook");
    run_burnt_toast("Claude Code", "Claude Code 已完成响应，等待你的下一条 prompt", &icon, "Default");
    println!("  -> 已发送\n");

    // 2. 模拟 PermissionRequest hook
    println!("[2/2] 模拟 PermissionRequest hook");
    run_burnt_toast("Claude Code", "Claude Code 需要你的权限批准", &icon, "SMS");
    println!("  -> 已发送\n");

    println!("=== 测试完成 ===");
}

fn run_burnt_toast(title: &str, message: &str, icon: &str, sound: &str) {
    // Escape single quotes for PowerShell: ' → ''
    let title_esc = title.replace('\'', "''");
    let msg_esc = message.replace('\'', "''");
    let icon_esc = icon.replace('\'', "''");

    let ps_cmd = format!(
        "New-BurntToastNotification -Text '{title}', '{msg}' -AppLogo '{icon}' -Sound '{sound}'",
        title = title_esc,
        msg = msg_esc,
        icon = icon_esc,
        sound = sound,
    );

    let output = Command::new("pwsh.exe")
        .args(&["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
        .output()
        .expect("failed to run pwsh.exe");

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprintln!("pwsh error: {}", stderr);
    }
}
