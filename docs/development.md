# 开发文档

## 项目结构

```
totp/
├── Cargo.toml          # 项目配置与依赖
├── README.md           # 用户文档
├── docs/
│   └── development.md  # 本文件
└── src/
    └── main.rs         # 全部源码（单文件）
```

## 技术栈

| 组件 | 版本 | 用途 |
|------|------|------|
| Rust | edition 2024 | 语言 |
| [totp-rs](https://docs.rs/totp-rs/5) | 5.x | TOTP 核心算法 |
| [clap](https://docs.rs/clap/4) | 4.x（derive） | CLI 参数解析 |

### totp-rs 启用的 features

- `gen_secret` — 提供 `Secret::generate_secret()`（CSPRNG 160-bit 密钥生成）
- `otpauth` — 提供 `TOTP::new()` 的 7 参数版本和 `get_url()` 方法（OTPAuth URI 生成）

## 构建

```bash
# Debug
cargo build

# Release（启用 LTO + strip）
cargo build --release
```

Release profile 配置：

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
```

## 架构设计

### 代码组织

单文件 `main.rs`，按职责分为以下部分：

1. **CLI 定义**（`Cli` / `Commands` 枚举）— clap derive 宏定义三个子命令
2. **辅助函数**
   - `parse_algorithm()` — 字符串转 `Algorithm` 枚举，大小写不敏感
   - `build_totp_checked()` — 用于 `generate`，调用 `TOTP::new()` 执行安全校验（密钥 >= 128 位）
   - `build_totp_unchecked()` — 用于 `code` / `verify`，调用 `TOTP::new_unchecked()` 接受任意用户密钥
   - `decode_secret()` — Base32 解码，自动去除空格，空值检查
   - `render_bar()` — 进度条渲染
3. **子命令逻辑**（`main()` 中的 `match`）

### 设计决策

**`generate` 使用 checked，`code`/`verify` 使用 unchecked：**

- `generate` 生成新密钥时，通过 `TOTP::new()` 强制校验密钥长度 >= 128 位，确保安全性
- `code` / `verify` 接受用户已有密钥，使用 `TOTP::new_unchecked()` 跳过校验，兼容各种来源的密钥

**`code` / `verify` 使用位置参数：**

- `secret` 和 `token` 作为位置参数而非命名参数（`--secret` / `--token`），简化输入
- 可选参数（`--digits`、`--algorithm`、`--step`）仍为命名参数

**`generate` 的 `--account` 可选：**

- 省略时进入简化模式，仅输出密钥和基本参数
- 提供时输出完整信息，包含 OTPAuth URI

**follow 模式实现：**

- 200ms 轮询间隔，平衡 CPU 占用与显示流畅度
- `\r` 原地覆盖实现单行刷新
- 验证码变更时 `\r\n` 换行，保留历史记录

### 退出码规范

| 退出码 | 来源 | 含义 |
|--------|------|------|
| 0 | 正常 | 操作成功 |
| 1 | `process::exit(1)` | 业务错误（验证失败、无效输入） |
| 2 | clap / `process::exit(2)` | 参数解析错误 / 系统时间错误 |

### 安全性

- 密钥生成使用 CSPRNG（`Secret::generate_secret()`，基于 `rand` crate）
- 生成的密钥为 160-bit，符合 RFC 4226 最低 128-bit 要求
- 验证码比对由 `totp-rs` 内部使用 `constant_time_eq` 进行常量时间比较，防止时序攻击
- `decode_secret()` 在解码前清理空白字符并校验非空

## 依赖关系

核心依赖链：

```
ft
├── clap 4 (derive)     — CLI 框架
└── totp-rs 5
    ├── hmac + sha1/sha2 — HMAC-SHA 算法
    ├── base32           — 密钥编解码
    ├── constant_time_eq — 安全比较
    ├── rand             — CSPRNG（gen_secret feature）
    └── url              — OTPAuth URI（otpauth feature）
```

## 扩展指南

### 添加新子命令

1. 在 `Commands` 枚举中添加新变体
2. 在 `main()` 的 `match` 中添加对应分支
3. 如需 TOTP 实例，根据场景选择 `build_totp_checked()` 或 `build_totp_unchecked()`

### 添加新算法

在 `parse_algorithm()` 中添加新的匹配分支，同时需要 `totp-rs` 支持对应算法。
