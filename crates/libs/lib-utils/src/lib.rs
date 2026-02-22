//! The utils module is designed to export independent sub-modules to the application code.
//!
//! Note: Even if the util sub-modules consist of a single file, they contain their own errors
//!       for improved compartmentalization.
//!

use std::fs;
use std::path::Path;

pub mod b64;
pub mod envs;
pub mod time;

/// 获取服务版本号（永不失败）
///
/// 优先级：
/// 1. 环境变量 SERVICE_VERSION
/// 2. 项目根目录 VERSION 文件
/// 3. Cargo.toml 中的 version
/// 4. 硬编码默认版本
pub fn get_version() -> String {
    // 1️⃣ 环境变量（CI / Docker 最常用）
    if let Ok(v) = std::env::var("SERVICE_VERSION") {
        if !v.trim().is_empty() {
            return v;
        }
    }

    // 2️⃣ VERSION 文件
    let version_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("VERSION");
    if let Ok(content) = fs::read_to_string(version_path) {
        let v = content.trim();
        if !v.is_empty() {
            return v.to_string();
        }
    }

    // 3️⃣ Cargo.toml 里的版本
    let cargo_version = env!("CARGO_PKG_VERSION");
    if !cargo_version.is_empty() {
        return cargo_version.to_string();
    }

    // 4️⃣ 最终兜底（理论上永远不会到这）
    "0.1.0".to_string()
}
