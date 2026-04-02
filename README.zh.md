# codex-notifier

一个面向 Windows 的本地通知工具，用来把 Codex 事件或手动消息转换成桌面提醒。

它目前会做两件事：

- 发送 Windows Toast 通知
- 在通知时执行一次默认的全屏闪屏效果

项目目标很明确：保持轻量、直接、易集成，适合放进本地开发环境里长期使用。

## 平台

- 仅支持 Windows

## 功能

- 支持手动发送通知
- 支持接收 Codex 的 JSON payload
- 自动把 `agent-turn-complete` 事件整理成适合展示的标题和正文
- 发送通知时固定执行一次默认闪屏效果

## 命令行

查看帮助：

```powershell
codex-notifier --help
```

发送一条手动通知：

```powershell
codex-notifier manual "Build finished" "The release build completed successfully."
```

处理一条 Codex payload：

```powershell
codex-notifier codex --json "{...}"
```

如果不传子命令，程序会发送一条默认测试通知：

```powershell
codex-notifier
```

## 和 Codex 集成

先构建 release：

```powershell
cargo build --release
```

然后在 `~/.codex/config.toml` 里把 `notify` 指到当前项目的 release 产物，例如：

```toml
notify = [
  "D:\\path\\to\\codex-notifier\\target\\release\\codex-notifier.exe",
  "codex",
  "--json"
]
```

Codex 会把 payload 作为最后一个参数传给 `--json`。

## 开发

本地运行：

```powershell
cargo run -- manual "Test" "Hello from codex-notifier"
```

格式检查：

```powershell
cargo fmt -- --check
```

Lint：

```powershell
cargo clippy --all-targets --all-features -- -D warnings
```

测试：

```powershell
cargo test
```

构建 release：

```powershell
cargo build --release
```

## 实现说明

- CLI 解析使用 `clap`
- Codex payload 解析使用 `serde` / `serde_json`
- Toast 通知使用 `winrt-notification`
- 全屏闪屏使用 `screen-flash = "0.1.1"`

## 项目结构

```text
src/
  app.rs            # 主流程编排
  cli.rs            # 命令行参数定义
  codex.rs          # Codex payload -> NotificationContent
  lib.rs            # 库入口与导出
  main.rs           # 二进制入口
  notification.rs   # Windows Toast 通知发送
```

## 许可证

本项目采用双许可证，你可以任选其一使用：

- MIT License
- Apache License, Version 2.0
