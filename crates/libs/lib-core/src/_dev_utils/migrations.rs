use crate::_dev_utils::dev_db::{Db, new_db_pool, pexec};
use std::fs;
use std::path::{Path, PathBuf};
use tracing::info;
use tracing::warn;

// -------------------------------
// Run Migrations
// -------------------------------
pub async fn run_migrations<P: AsRef<Path>>(path: P) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(debug_assertions)]
    {
        let path = path.as_ref();

        // 如果路径不存在，直接跳过
        if !path.exists() {
            warn!(
                "Migration directory not found: {:?}. Skipping migrations.",
                path
            );
            return Ok(());
        }

        // 如果不是目录
        if !path.is_dir() {
            warn!(
                "Migration path is not a directory: {:?}. Skipping migrations.",
                path
            );
            return Ok(());
        }

        info!("Executing migrations in {:?}", path);

        let database_url = std::env::var("SERVICE_DB_URL")
            .expect("SERVICE_DB_URL environment variable must be set");

        // 读取 SQL 文件
        let mut paths: Vec<PathBuf> = fs::read_dir(path)?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.extension().is_some_and(|ext| ext == "sql"))
            .collect();

        // 如果没有 SQL 脚本，提示并返回
        if paths.is_empty() {
            warn!(
                "No migration files (.sql) found in {:?}. Nothing to apply.",
                path
            );
            return Ok(());
        }
        // 排序执行
        paths.sort();

        // 创建数据库 00-recreate-db.sql
        if let Some(pos) = paths.iter().position(|p| p.ends_with("00-recreate-db.sql")) {
            let recreate_path = paths.remove(pos);
            // 先替换为默认数据库 postgres
            let root_db_url = replace_db_name(&database_url, "postgres");
            let root_db = new_db_pool(&root_db_url).await?;
            // 执行 recreate 数据库脚本
            pexec(&root_db, &recreate_path).await?;
        }
        let db = new_db_pool(&database_url).await?;
        // 先创建触发器
        init_update_updated_at_function(&db).await?;

        // 遍历执行脚本
        for file in paths {
            // 排除 "00-recreate-db.sql"
            if file.ends_with("00-recreate-db.sql") {
                continue;
            }
            info!("Applying migration: {:?}", file);
            pexec(&db, &file).await?;
        }

        info!("All migrations completed.");
    }

    Ok(())
}

fn replace_db_name(database_url: &str, new_db: &str) -> String {
    // 解析最后一个 '/' 后的部分为数据库名
    match database_url.rsplit_once('/') {
        Some((prefix, _old_db)) => format!("{}/{}", prefix, new_db),
        None => database_url.to_string(), // 格式不对则返回原 URL
    }
}

/// 初始化全局触发器函数 `update_updated_at_column`
/// 仅创建函数，触发器可在各表单独创建
pub async fn init_update_updated_at_function(db: &Db) -> Result<(), sqlx::Error> {
    let sql = r#"
        CREATE OR REPLACE FUNCTION update_updated_at_column()
        RETURNS TRIGGER AS $$
        BEGIN
            NEW.updated_at = CURRENT_TIMESTAMP;
            RETURN NEW;
        END
        $$ LANGUAGE plpgsql;
    "#;

    sqlx::query(sql).execute(db).await?;

    Ok(())
}
