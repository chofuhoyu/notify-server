use std::env;
use std::thread;
use std::time::Duration;
use winrt_toast_reborn::content::image::ImagePlacement;
use winrt_toast_reborn::{Image, Text, Toast, ToastDuration, ToastManager};

fn main() {
    let userprofile = env::var("USERPROFILE").expect("USERPROFILE not set");
    let icon_path = format!("{userprofile}\\.dotfiles\\icon\\claude_code.png");

    println!("=== winrt-toast-reborn 通知测试 ===\n");
    println!("USERPROFILE: {userprofile}");
    println!("icon:        {icon_path}\n");

    let manager = ToastManager::new(ToastManager::POWERSHELL_AUM_ID);

    // 1. 模拟 Stop hook
    println!("[1/2] 模拟 Stop hook");
    show_toast(
        &manager,
        "Claude Code",
        "Claude Code 已完成响应，等待你的下一条 prompt",
        &icon_path,
        ToastDuration::Short,
    );
    println!("  -> 已发送\n");
    thread::sleep(Duration::from_secs(5));

    // 2. 模拟 PermissionRequest hook
    println!("[2/2] 模拟 PermissionRequest hook");
    show_toast(
        &manager,
        "Claude Code",
        "Claude Code 需要你的权限批准",
        &icon_path,
        ToastDuration::Short,
    );
    println!("  -> 已发送\n");

    println!("=== 测试完成 ===");
}

fn show_toast(
    manager: &ToastManager,
    title: &str,
    message: &str,
    icon: &str,
    duration: ToastDuration,
) {
    let image = Image::new_local(icon)
        .unwrap()
        .with_placement(ImagePlacement::AppLogoOverride);

    let mut toast = Toast::new();
    toast
        .text1(title)
        .text2(Text::new(message))
        .image(2, image)
        .duration(duration);

    manager.show(&toast).expect("failed to show toast");
}
