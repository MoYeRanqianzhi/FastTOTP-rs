# ft (FastTOTP)

基于 Rust 的高性能 TOTP 命令行工具，兼容 Google Authenticator。

## 安装

```bash
cargo build --release
```

产物位于 `target/release/ft`（Windows 下为 `ft.exe`）。

## 快速开始

```bash
# 生成密钥
ft generate

# 用密钥生成验证码
ft code JBSWY3DPEHPK3PXP

# 验证
ft verify JBSWY3DPEHPK3PXP 123456
```

## 命令

### generate — 生成密钥

```bash
# 简化模式：仅输出密钥
ft generate

# 完整模式：附带 OTPAuth URI（可导入 Google Authenticator）
ft generate --account user@example.com

# 自定义参数
ft generate --account user@example.com --issuer MyApp --algorithm SHA256 --digits 8 --step 60
```

| 参数 | 短写 | 默认值 | 说明 |
|------|------|--------|------|
| `--account` | `-a` | 无（可选） | 账户名称，提供后输出 OTPAuth URI |
| `--issuer` | `-i` | FastTOTP | 发行方名称 |
| `--digits` | `-d` | 6 | 验证码位数（6 或 8） |
| `--algorithm` | | SHA1 | 算法（SHA1 / SHA256 / SHA512） |
| `--step` | `-s` | 30 | 时间步长（秒） |

**输出示例（简化模式）：**
```
=== TOTP 密钥已生成 ===
算法:     SHA1
位数:     6
步长:     30s
密钥:     YKLKPVISCZV6BSYB4N7L3WEPFJGTNE3L
```

**输出示例（完整模式）：**
```
=== TOTP 密钥已生成 ===
账户:     user@example.com
发行方:   MyApp
算法:     SHA1
位数:     6
步长:     30s
密钥:     MRTE6Y7AO5DURJHWRNOVVLHF6YRBK2AE
OTPAuth:  otpauth://totp/MyApp:user%40example.com?secret=MRTE6Y7AO5DURJHWRNOVVLHF6YRBK2AE&issuer=MyApp
```

### code — 生成验证码

```bash
# 单次输出
ft code JBSWY3DPEHPK3PXP

# 持续刷新模式（Ctrl+C 退出）
ft code JBSWY3DPEHPK3PXP -f

# 自定义参数
ft code JBSWY3DPEHPK3PXP --algorithm SHA256 --digits 8 --step 60
```

| 参数 | 短写 | 默认值 | 说明 |
|------|------|--------|------|
| `<SECRET>` | | 必填 | Base32 编码的密钥（位置参数） |
| `--follow` | `-f` | 关闭 | 持续刷新，实时显示验证码和倒计时进度条 |
| `--digits` | `-d` | 6 | 验证码位数 |
| `--algorithm` | | SHA1 | 算法 |
| `--step` | `-p` | 30 | 时间步长（秒） |

**单次输出：**
```
验证码: 072049
剩余有效时间: 26s
```

**持续刷新模式（`-f`）：**
```
  072049  [█████████░░░░░░░░░░░] 14s
```
验证码切换时自动换行保留历史记录。

### verify — 验证码校验

```bash
# 基本验证
ft verify JBSWY3DPEHPK3PXP 072049

# 严格模式（不允许时间偏移）
ft verify JBSWY3DPEHPK3PXP 072049 --skew 0

# 自定义参数
ft verify JBSWY3DPEHPK3PXP 072049 --algorithm SHA256 --digits 8 --step 60
```

| 参数 | 短写 | 默认值 | 说明 |
|------|------|--------|------|
| `<SECRET>` | | 必填 | Base32 编码的密钥（位置参数） |
| `<TOKEN>` | | 必填 | 待验证的 TOTP 验证码（位置参数） |
| `--digits` | `-d` | 6 | 验证码位数 |
| `--algorithm` | | SHA1 | 算法 |
| `--step` | `-p` | 30 | 时间步长（秒） |
| `--skew` | | 1 | 允许的时间偏移步数（前后各 N 步有效） |

验证通过退出码为 `0`，失败为 `1`。

## 典型工作流

```bash
# 1. 生成密钥并导入 Google Authenticator
ft generate -a me@example.com -i GitHub
# 将输出的 OTPAuth URI 制作二维码扫入手机

# 2. 命令行持续监视验证码
ft code YKLKPVISCZV6BSYB4N7L3WEPFJGTNE3L -f

# 3. 脚本中自动验证
token=$(ft code YKLKPVISCZV6BSYB4N7L3WEPFJGTNE3L | awk '{print $2}')
ft verify YKLKPVISCZV6BSYB4N7L3WEPFJGTNE3L "$token" && echo "OK"
```

## 退出码

| 退出码 | 含义 |
|--------|------|
| 0 | 成功 |
| 1 | 验证失败 / 输入错误 |
| 2 | 参数解析错误 / 系统错误 |
