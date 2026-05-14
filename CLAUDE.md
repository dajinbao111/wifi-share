# wifi-share

Windows WiFi 热点共享 CLI 工具。将一张网卡的互联网连接通过另一张无线网卡以 WiFi 热点形式共享。

## 技术栈

- Rust 2021 edition
- `windows` crate (WinRT + Win32 + COM 绑定)
- `clap` CLI 框架
- `serde` + `toml` 配置管理
- `anyhow` / `thiserror` 错误处理

## 项目结构

```
src/
├── main.rs            # CLI 入口 + 命令分派
├── adapter.rs         # 网卡枚举与能力检测 (GetAdaptersAddresses + WlanEnumInterfaces)
├── tethering.rs       # WinRT 热点管理 (NetworkOperatorTetheringManager)
├── hosted_network.rs  # WLAN Hosted Network fallback
├── ics.rs             # ICS 共享配置 (COM NetSharingManager)
├── hotspot.rs         # 启停编排层
├── config.rs          # 配置文件读写 (~/.wifi-share.toml)
└── error.rs           # 错误类型定义
```

## CLI 命令

```
wifi-share list                                    # 列出所有网卡及状态
wifi-share start [--share-adapter] [--hotspot-adapter] [--ssid] [--password]  # 启动热点
wifi-share stop                                    # 停止热点
wifi-share status                                  # 查看共享状态
wifi-share config show                             # 查看默认配置
wifi-share config set --ssid X --password X        # 设置默认配置
```

## 关键约束

- **仅 Windows 10 (1803+) / Windows 11**
- **必须管理员权限运行** — 涉及网络栈操作和 ICS 配置
- 热点方案优先级：WinRT TetheringManager > WLAN Hosted Network
- 启动顺序：先启动热点（创建虚拟适配器），再配置 ICS（绑定虚拟适配器）

## 开发阶段

当前进度：Phase 1（基础设施）— CLI 框架和错误类型已就绪

1. 基础设施（CLI + 错误类型 + 权限检测）
2. 网卡管理（枚举 + 类型识别 + 互联网检测）
3. 热点管理（WinRT Tethering + Hosted Network fallback）
4. ICS 共享配置（COM NetSharingManager）
5. 集成与完善（完整启停流程 + 配置 + 测试）
