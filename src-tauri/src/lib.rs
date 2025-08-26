use tauri_plugin_sql::{Migration, MigrationKind};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 2. 定义我们的数据库初始化“迁移脚本”
    let migrations = vec![
        // Migration 0: 创建我们的核心数据表
        Migration {
            version: 1,
            description: "create_initial_tables",
            sql: "CREATE TABLE weight_records (
                    id TEXT PRIMARY KEY NOT NULL,
                    weight REAL NOT NULL,
                    date TEXT NOT NULL UNIQUE,
                    notes TEXT
                );",
            kind: MigrationKind::Up,
        },
    ];
    tauri::Builder::default()
        .plugin(
            tauri_plugin_sql::Builder::new()
                .add_migrations("sqlite:keeper.db", migrations)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
