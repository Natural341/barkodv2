mod commands;
mod database;
mod models;

pub use commands::*;
pub use database::*;
pub use models::*;

use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // Initialize MySQL connection pool
            let pool = init_db().expect("Failed to connect to MySQL database");
            
            app.manage(DbState(Mutex::new(pool)));
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_all_items,
            get_item_by_sku,
            add_item,
            update_item,
            delete_item,
            update_quantity,
            process_sale,
            get_transactions,
            export_to_csv,
            get_dashboard_stats,
            get_recent_activities,
            log_activity,
            get_category_stats,
            import_from_csv,
            clear_database,
            apply_price_change_by_category,
            get_sales_by_date_range,
            get_transactions_by_date_range,
            seed_database,
            update_transaction,
            // User authentication commands
            login,
            get_all_users,
            create_user,
            update_user,
            delete_user,
            change_password,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
