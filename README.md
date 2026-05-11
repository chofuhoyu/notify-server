# notify-server

在 Windows 本机运行的 HTTP 通知服务，通过 [BurntToast](https://github.com/Windos/BurntToast) PowerShell 模块发送 Windows 桌面通知。

## 背景

WSL2 的 `binfmt_misc` interop 在某些版本中存在 bug，导致 WSL 侧无法直接调用 Windows 原生通知。网络栈的稳定性通常优于 interop，因此本工具选择通过 HTTP 请求来转发通知：WSL2 内通过 `curl` 向 Windows 本机发送请求，由 `notify-server` 调用 PowerShell + BurntToast 弹出通知。

## 依赖

**必需安装 [BurntToast](https://www.powershellgallery.com/packages/BurntToast) PowerShell 模块**，否则通知无法发送。

```powershell
Install-Module -Name BurntToast -Force
```

## 安装

```bash
cargo install notify-server
```

## 用法

```powershell
# 默认监听 127.0.0.1:6960
notify-server

# 自定义地址和图标
notify-server -l 127.0.0.1:8080 -p "C:\path\to\icon.png"

# 查看帮助
notify-server --help
```

启动后，通过 HTTP POST 发送通知：

```bash
curl -s -X POST http://localhost:6960/notify \
  -H "Content-Type: application/json" \
  -d '{"title":"标题","message":"通知内容"}'
```

带声音：

```bash
curl -s -X POST http://localhost:6960/notify \
  -H "Content-Type: application/json" \
  -d '{"title":"Claude Code","message":"处理完成","sound":"Default"}'
```

`sound` 可选值：Default, IM, Mail, Reminder, SMS, Alarm, Alarm2-10, Call, Call2-10。

## 与 Claude Code 集成

在 `~/.claude/settings.json` 中配置 hooks：

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "bash $HOME/.claude/notify.sh 'Claude Code' 'Claude Code 已完成响应，等待你的下一条 prompt' 'stop'"
          }
        ]
      }
    ]
  }
}
```

`notify.sh` 示例见 [examples/notify.sh](examples/notify.sh)。

## License

MIT
