use mysql::*;
use mysql::prelude::*;
use std::sync::Mutex;

pub struct DbState(pub Mutex<Pool>);

/// Initialize MySQL connection pool and create tables
pub fn init_db() -> Result<Pool, mysql::Error> {
    // First, connect without database to create it if needed
    let opts_no_db = OptsBuilder::new()
        .ip_or_hostname(Some("127.0.0.1"))
        .tcp_port(3306)
        .user(Some("root"))
        .pass(Some::<String>("".to_string()));

    let pool_no_db = Pool::new(opts_no_db)?;
    let mut conn_no_db = pool_no_db.get_conn()?;
    
    // Create database if not exists
    conn_no_db.query_drop("CREATE DATABASE IF NOT EXISTS nexus_inventory CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci")?;
    drop(conn_no_db);
    drop(pool_no_db);

    // Now connect to the database
    let opts = OptsBuilder::new()
        .ip_or_hostname(Some("127.0.0.1"))
        .tcp_port(3306)
        .user(Some("root"))
        .pass(Some::<String>("".to_string()))
        .db_name(Some("nexus_inventory"));

    let pool = Pool::new(opts)?;
    let mut conn = pool.get_conn()?;

    // Create inventory_items table
    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS inventory_items (
            id VARCHAR(36) PRIMARY KEY,
            sku VARCHAR(50) UNIQUE NOT NULL,
            name VARCHAR(255) NOT NULL,
            category VARCHAR(100) DEFAULT 'General',
            quantity INT DEFAULT 0,
            location VARCHAR(255) DEFAULT '',
            price DECIMAL(10,2) DEFAULT 0.00,
            cost_price DECIMAL(10,2) DEFAULT 0.00,
            image TEXT,
            description TEXT,
            ai_tags TEXT,
            last_updated VARCHAR(50) NOT NULL,
            currency VARCHAR(10) DEFAULT 'TL'
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4"
    )?;

    // Create transactions table
    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS transactions (
            id VARCHAR(36) PRIMARY KEY,
            items TEXT NOT NULL,
            total DECIMAL(10,2) NOT NULL,
            payment_method VARCHAR(50) DEFAULT 'CASH',
            transaction_type VARCHAR(20) DEFAULT 'SALE',
            note TEXT,
            created_at VARCHAR(50) NOT NULL
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4"
    )?;

    // Create settings table
    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS settings (
            `key` VARCHAR(100) PRIMARY KEY,
            value TEXT
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4"
    )?;

    // Create activity_log table
    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS activity_log (
            id INT AUTO_INCREMENT PRIMARY KEY,
            action_type VARCHAR(50) NOT NULL,
            description TEXT NOT NULL,
            item_id VARCHAR(36),
            item_name VARCHAR(255),
            quantity_change INT,
            value DECIMAL(10,2),
            created_at VARCHAR(50) NOT NULL
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4"
    )?;

    // Create users table
    conn.query_drop(
        r"CREATE TABLE IF NOT EXISTS users (
            id VARCHAR(36) PRIMARY KEY,
            username VARCHAR(50) UNIQUE NOT NULL,
            password_hash VARCHAR(255) NOT NULL,
            display_name VARCHAR(100) NOT NULL,
            role VARCHAR(20) NOT NULL DEFAULT 'user',
            created_at VARCHAR(50) NOT NULL,
            last_login VARCHAR(50)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4"
    )?;

    // Create default admin user if no users exist
    let user_count: i32 = conn.query_first("SELECT COUNT(*) FROM users")?.unwrap_or(0);

    if user_count == 0 {
        let admin_id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        conn.exec_drop(
            r"INSERT INTO users (id, username, password_hash, display_name, role, created_at) 
              VALUES (?, ?, ?, ?, ?, ?)",
            (&admin_id, "admin", "admin123_hashed", "Yönetici", "admin", &now),
        )?;
    }

    Ok(pool)
}
