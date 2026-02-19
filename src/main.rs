use clap::{Parser, Subcommand};
use std::io::{self, Write};
use std::process;
use std::thread;
use std::time::Duration;
use totp_rs::{Algorithm, Secret, TOTP};

#[derive(Parser)]
#[command(name = "ft", about = "Fast TOTP - TOTP 命令行工具", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 生成 Google Authenticator 兼容的 TOTP 密钥
    Generate {
        /// 账户名称（如邮箱），省略则仅生成密钥
        #[arg(short, long)]
        account: Option<String>,
        /// 发行方名称
        #[arg(short, long, default_value = "FastTOTP")]
        issuer: String,
        /// TOTP 位数 (6 或 8)
        #[arg(short, long, default_value_t = 6)]
        digits: usize,
        /// 算法 (SHA1, SHA256, SHA512)
        #[arg(long, default_value = "SHA1")]
        algorithm: String,
        /// 时间步长（秒）
        #[arg(short, long, default_value_t = 30)]
        step: u64,
    },
    /// 根据密钥实时生成 TOTP 验证码
    Code {
        /// Base32 编码的密钥
        secret: String,
        /// TOTP 位数
        #[arg(short, long, default_value_t = 6)]
        digits: usize,
        /// 算法 (SHA1, SHA256, SHA512)
        #[arg(long, default_value = "SHA1")]
        algorithm: String,
        /// 时间步长（秒）
        #[arg(short = 'p', long, default_value_t = 30)]
        step: u64,
        /// 持续刷新模式
        #[arg(short, long)]
        follow: bool,
    },
    /// 验证 TOTP 验证码
    Verify {
        /// Base32 编码的密钥
        secret: String,
        /// 待验证的 TOTP 验证码
        token: String,
        /// TOTP 位数
        #[arg(short, long, default_value_t = 6)]
        digits: usize,
        /// 算法 (SHA1, SHA256, SHA512)
        #[arg(long, default_value = "SHA1")]
        algorithm: String,
        /// 时间步长（秒）
        #[arg(short = 'p', long, default_value_t = 30)]
        step: u64,
        /// 允许的时间偏移步数（前后各 skew 步有效）
        #[arg(long, default_value_t = 1)]
        skew: u8,
    },
}

fn parse_algorithm(s: &str) -> Result<Algorithm, String> {
    match s.to_uppercase().as_str() {
        "SHA1" => Ok(Algorithm::SHA1),
        "SHA256" => Ok(Algorithm::SHA256),
        "SHA512" => Ok(Algorithm::SHA512),
        _ => Err(format!("不支持的算法: {}（可选: SHA1, SHA256, SHA512）", s)),
    }
}

fn build_totp_checked(
    algorithm: Algorithm,
    digits: usize,
    skew: u8,
    step: u64,
    secret_bytes: Vec<u8>,
    issuer: Option<String>,
    account: &str,
) -> TOTP {
    TOTP::new(algorithm, digits, skew, step, secret_bytes, issuer, account.to_string())
        .unwrap_or_else(|e| {
            eprintln!("错误: 创建 TOTP 实例失败: {e}");
            process::exit(1);
        })
}

fn build_totp_unchecked(
    algorithm: Algorithm,
    digits: usize,
    skew: u8,
    step: u64,
    secret_bytes: Vec<u8>,
) -> TOTP {
    TOTP::new_unchecked(algorithm, digits, skew, step, secret_bytes, None, String::new())
}

fn decode_secret(secret: &str) -> Vec<u8> {
    let cleaned: String = secret.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.is_empty() {
        eprintln!("错误: 密钥不能为空");
        process::exit(1);
    }
    Secret::Encoded(cleaned)
        .to_bytes()
        .unwrap_or_else(|e| {
            eprintln!("错误: 密钥解码失败（请提供有效的 Base32 编码）: {e}");
            process::exit(1);
        })
}

fn render_bar(ttl: u64, step: u64) -> String {
    let width: u64 = 20;
    let filled = if step > 0 { ttl * width / step } else { 0 };
    let empty = width - filled;
    format!("[{}{}]", "█".repeat(filled as usize), "░".repeat(empty as usize))
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Generate {
            account,
            issuer,
            digits,
            algorithm,
            step,
        } => {
            let algo = parse_algorithm(&algorithm).unwrap_or_else(|e| {
                eprintln!("错误: {e}");
                process::exit(1);
            });

            let secret = Secret::generate_secret();
            let secret_bytes = secret.to_bytes().unwrap_or_else(|e| {
                eprintln!("错误: 密钥生成失败: {e}");
                process::exit(1);
            });

            let base32 = Secret::Raw(secret_bytes.clone()).to_encoded().to_string();

            println!("=== TOTP 密钥已生成 ===");
            if let Some(ref acct) = account {
                let totp = build_totp_checked(
                    algo,
                    digits,
                    1,
                    step,
                    secret_bytes,
                    Some(issuer.clone()),
                    acct,
                );
                println!("账户:     {acct}");
                println!("发行方:   {issuer}");
                println!("算法:     {algorithm}");
                println!("位数:     {digits}");
                println!("步长:     {step}s");
                println!("密钥:     {base32}");
                println!("OTPAuth:  {}", totp.get_url());
            } else {
                println!("算法:     {algorithm}");
                println!("位数:     {digits}");
                println!("步长:     {step}s");
                println!("密钥:     {base32}");
            }
        }

        Commands::Code {
            secret,
            digits,
            algorithm,
            step,
            follow,
        } => {
            let algo = parse_algorithm(&algorithm).unwrap_or_else(|e| {
                eprintln!("错误: {e}");
                process::exit(1);
            });

            let secret_bytes = decode_secret(&secret);
            let totp = build_totp_unchecked(algo, digits, 1, step, secret_bytes);

            if follow {
                let mut last_code = String::new();
                loop {
                    let code = totp.generate_current().unwrap_or_else(|e| {
                        eprintln!("\r\n错误: 生成验证码失败: {e}");
                        process::exit(1);
                    });
                    let ttl = totp.ttl().unwrap_or_else(|e| {
                        eprintln!("\r\n错误: 获取剩余时间失败: {e}");
                        process::exit(1);
                    });

                    if code != last_code {
                        if !last_code.is_empty() {
                            print!("\r\n");
                        }
                        last_code = code.clone();
                    }

                    let bar = render_bar(ttl, step);
                    print!("\r  {code}  {bar} {ttl:>2}s ");
                    io::stdout().flush().unwrap();

                    thread::sleep(Duration::from_millis(200));
                }
            } else {
                let code = totp.generate_current().unwrap_or_else(|e| {
                    eprintln!("错误: 生成验证码失败: {e}");
                    process::exit(1);
                });
                let ttl = totp.ttl().unwrap_or_else(|e| {
                    eprintln!("错误: 获取剩余时间失败: {e}");
                    process::exit(1);
                });
                println!("验证码: {code}");
                println!("剩余有效时间: {ttl}s");
            }
        }

        Commands::Verify {
            secret,
            token,
            digits,
            algorithm,
            step,
            skew,
        } => {
            let algo = parse_algorithm(&algorithm).unwrap_or_else(|e| {
                eprintln!("错误: {e}");
                process::exit(1);
            });

            let secret_bytes = decode_secret(&secret);
            let totp = build_totp_unchecked(algo, digits, skew, step, secret_bytes);

            match totp.check_current(&token) {
                Ok(true) => {
                    println!("验证通过 ✓");
                    println!("验证码 {token} 有效");
                }
                Ok(false) => {
                    println!("验证失败 ✗");
                    println!("验证码 {token} 无效或已过期");
                    process::exit(1);
                }
                Err(e) => {
                    eprintln!("错误: 验证过程出错: {e}");
                    process::exit(2);
                }
            }
        }
    }
}
