<!-- Modified for PPim by xiaokelongxia on 2026-11-16; see NOTICE. -->
# PPim v0.4.31

首个 PPim 桌面安装包版本，基于 CodexHub 0.4.30，保留原有远程控制、IM 接入和 AI Gateway 功能。

- 软件标题、菜单、提示、托盘、安装目录和安装包名称统一使用 **PPim**。
- AI Gateway 页面新增 **PPToken · API 中转站**介绍，以及可点击的 [pptoken.cc](https://pptoken.cc) 官网链接。
- 「关于 PPim」保留详细服务介绍与链接，支持中文和英文界面。
- 软件更新入口指向本仓库，保留 Apache-2.0 许可及上游版权说明。

## 下载与安装

| 平台 | 文件 | 安装方式 |
| --- | --- | --- |
| macOS（Apple Silicon / Intel） | `PPim-v0.4.31-macos-universal.dmg` | 打开镜像，将 PPim 拖入 Applications |
| Windows x64 | `PPim-v0.4.31-windows-x64.msi` | 运行安装程序 |
| Windows x64 便携版 | `PPim-v0.4.31-windows-x64.zip` | 解压并运行 PPim.exe |
| Linux x86_64 | `PPim.Linux.x86_64.AppImage` | 赋予执行权限后运行 |
| Linux x86_64 压缩包 | `PPim.Linux.x86_64.tar.gz` | 解压后运行 bin/ppim |

本次 Windows 安装包未使用发布者证书签名；macOS 安装包使用临时签名，未经过 Apple 公证。系统可能要求手动确认后才能打开。请仅从本仓库下载，SHA-256 与文件大小见对应平台的 `latest-*.json`。

打开软件后，在 AI Gateway 页面或「帮助 → 关于 PPim」查看 PPToken 介绍与官网链接。PPToken 为可选服务，访问链接不会自动更换模型渠道。
