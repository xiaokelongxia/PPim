<!-- Modified for PPim by xiaokelongxia on 2026-11-29; see NOTICE. -->
# PPim v1.01

<p><img src="https://raw.githubusercontent.com/xiaokelongxia/PPim/v1.01/packaging/brand/ppimlogo.jpeg" width="112" alt="PPim Logo"></p>

**PPim** 是一款开源的 Codex 远程控制与 AI 网关工具，让手机和电脑上的 AI 编程协作更方便。通过飞书、微信、Telegram 等聊天工具，你可以远程发起任务、查看进度、处理审批，并继续本地的 Codex 会话。内置 AI Gateway 支持多模型渠道配置、模型映射和请求日志，也可搭配 [PPToken（pptoken.cc）](https://pptoken.cc/) API 中转服务使用。支持 macOS、Windows 和 Linux，采用 Apache-2.0 协议开源，方便个人使用与二次开发。

本次更新：修复 Windows 缩放和小窗口下文字截断、页面内容显示不全的问题。状态卡片按内容展开，状态分组、按钮和模型选项自动换行；空间不足时可滚动查看完整内容。

公开版本为 **v1.01**，安装器内部版本为 **1.0.1**。

## 下载与安装

[官网本地下载](https://ppim.cc/down/) · [GitHub 下载](https://github.com/xiaokelongxia/PPim/releases/tag/v1.01)

| 平台 | 文件 | 安装方式 |
| --- | --- | --- |
| macOS（Apple Silicon / Intel） | `PPim-v1.01-macos-universal.dmg` | 打开镜像，将 PPim 拖入 Applications |
| Windows x64 | `PPim-v1.01-windows-x64.msi` | 运行安装程序 |
| Windows x64 便携版 | `PPim-v1.01-windows-x64.zip` | 解压并运行 PPim.exe |
| Linux x86_64 | `PPim.Linux.x86_64.AppImage` | 赋予执行权限后运行 |
| Linux x86_64 压缩包 | `PPim.Linux.x86_64.tar.gz` | 解压后运行 bin/ppim |

本次 Windows 安装包未使用发布者证书签名；macOS 安装包使用临时签名，未经过 Apple 公证。系统可能要求手动确认后才能打开。请从官网或本仓库下载，SHA-256 校验值见官网下载中心，文件大小与校验值也可查看对应平台的 `latest-*.json`。

打开软件后，在 AI Gateway 页面或「帮助 → 关于 PPim」查看 PPToken 介绍与官网链接。PPToken 为可选服务，访问链接不会自动更换模型渠道。
