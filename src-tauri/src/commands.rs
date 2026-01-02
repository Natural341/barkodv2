use crate::models::{CartItem, DashboardStats, InventoryItem, Transaction, SalesDataPoint, CategoryStats, ActivityLog, User, CreateUserRequest, UpdateUserRequest};
use mysql::*;
use mysql::prelude::*;
use tauri::State;
use crate::database::DbState;

#[tauri::command]
pub fn get_all_items(state: State<DbState>) -> Result<Vec<InventoryItem>, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.query("SELECT id, sku, name, category, quantity, location, price, cost_price, image, description, ai_tags, last_updated, currency FROM inventory_items").map_err(|e| e.to_string())?;
    
    let items: Vec<InventoryItem> = rows.into_iter().map(|row| {
        InventoryItem {
            id: row.get("id").unwrap_or_default(),
            sku: row.get("sku").unwrap_or_default(),
            name: row.get("name").unwrap_or_default(),
            category: row.get("category").unwrap_or_default(),
            quantity: row.get("quantity").unwrap_or(0),
            location: row.get("location").unwrap_or_default(),
            price: row.get("price").unwrap_or(0.0),
            cost_price: row.get("cost_price"),
            image: row.get("image"),
            description: row.get("description"),
            ai_tags: row.get::<String, _>("ai_tags").and_then(|s| serde_json::from_str(&s).ok()),
            last_updated: row.get("last_updated").unwrap_or_default(),
            currency: row.get("currency"),
        }
    }).collect();
    
    Ok(items)
}

#[tauri::command]
pub fn get_item_by_sku(state: State<DbState>, sku: String) -> Result<Option<InventoryItem>, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.exec("SELECT id, sku, name, category, quantity, location, price, cost_price, image, description, ai_tags, last_updated, currency FROM inventory_items WHERE sku = ?", (&sku,)).map_err(|e| e.to_string())?;
    
    let item = rows.into_iter().next().map(|row| {
        InventoryItem {
            id: row.get("id").unwrap_or_default(),
            sku: row.get("sku").unwrap_or_default(),
            name: row.get("name").unwrap_or_default(),
            category: row.get("category").unwrap_or_default(),
            quantity: row.get("quantity").unwrap_or(0),
            location: row.get("location").unwrap_or_default(),
            price: row.get("price").unwrap_or(0.0),
            cost_price: row.get("cost_price"),
            image: row.get("image"),
            description: row.get("description"),
            ai_tags: row.get::<String, _>("ai_tags").and_then(|s| serde_json::from_str(&s).ok()),
            last_updated: row.get("last_updated").unwrap_or_default(),
            currency: row.get("currency"),
        }
    });
    
    Ok(item)
}

#[tauri::command]
pub fn add_item(state: State<DbState>, item: InventoryItem) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    let ai_tags_str = serde_json::to_string(&item.ai_tags).unwrap_or("[]".to_string());
    
    conn.exec_drop(
        "INSERT INTO inventory_items (id, sku, name, category, quantity, location, price, cost_price, image, description, ai_tags, last_updated, currency) VALUES (:id, :sku, :name, :category, :quantity, :location, :price, :cost_price, :image, :description, :ai_tags, :last_updated, :currency)",
        params! {
            "id" => &item.id,
            "sku" => &item.sku,
            "name" => &item.name,
            "category" => &item.category,
            "quantity" => item.quantity,
            "location" => &item.location,
            "price" => item.price,
            "cost_price" => item.cost_price,
            "image" => &item.image,
            "description" => &item.description,
            "ai_tags" => &ai_tags_str,
            "last_updated" => &item.last_updated,
            "currency" => &item.currency,
        },
    ).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
pub fn update_item(state: State<DbState>, item: InventoryItem) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    let ai_tags_str = serde_json::to_string(&item.ai_tags).unwrap_or("[]".to_string());
    
    conn.exec_drop(
        "UPDATE inventory_items SET name = :name, category = :category, quantity = :quantity, location = :location, price = :price, cost_price = :cost_price, image = :image, description = :description, ai_tags = :ai_tags, last_updated = :last_updated, currency = :currency WHERE sku = :sku",
        params! {
            "name" => &item.name,
            "category" => &item.category,
            "quantity" => item.quantity,
            "location" => &item.location,
            "price" => item.price,
            "cost_price" => item.cost_price,
            "image" => &item.image,
            "description" => &item.description,
            "ai_tags" => &ai_tags_str,
            "last_updated" => &item.last_updated,
            "currency" => &item.currency,
            "sku" => &item.sku,
        },
    ).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
pub fn delete_item(state: State<DbState>, sku: String) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    conn.exec_drop("DELETE FROM inventory_items WHERE sku = ?", (&sku,)).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn update_quantity(state: State<DbState>, sku: String, quantity: i32) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();
    
    conn.exec_drop(
        "UPDATE inventory_items SET quantity = ?, last_updated = ? WHERE sku = ?",
        (quantity, &now, &sku)
    ).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
pub fn process_sale(
    state: State<DbState>, 
    cart_items: Vec<CartItem>, 
    payment_method: String, 
    transaction_type: String,
    note: Option<String>
) -> Result<Transaction, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let mut total = 0.0;
    for item in &cart_items {
        total += item.price * item.cart_quantity as f64;
    }
    if transaction_type == "RETURN" {
        total = -total;
    }

    let transaction_id = uuid::Uuid::new_v4().to_string();
    let created_at = chrono::Utc::now().to_rfc3339();
    let items_json = serde_json::to_string(&cart_items).map_err(|e| e.to_string())?;

    conn.exec_drop(
        "INSERT INTO transactions (id, items, total, payment_method, transaction_type, note, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        (&transaction_id, &items_json, total, &payment_method, &transaction_type, &note, &created_at),
    ).map_err(|e| e.to_string())?;

    // Update inventory
    for item in &cart_items {
        let current_qty: Option<i32> = conn.exec_first(
            "SELECT quantity FROM inventory_items WHERE sku = ?",
            (&item.sku,)
        ).map_err(|e| e.to_string())?;

        let current_qty = current_qty.unwrap_or(0);
        let new_qty = if transaction_type == "RETURN" {
            current_qty + item.cart_quantity
        } else {
            current_qty - item.cart_quantity
        };
        let final_qty = if new_qty < 0 { 0 } else { new_qty };

        conn.exec_drop(
            "UPDATE inventory_items SET quantity = ?, last_updated = ? WHERE sku = ?",
            (final_qty, &created_at, &item.sku),
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(Transaction {
        id: transaction_id,
        items: cart_items,
        total,
        payment_method,
        transaction_type,
        status: "completed".to_string(),
        note,
        created_at,
    })
}

#[tauri::command]
pub fn get_transactions(state: State<DbState>) -> Result<Vec<Transaction>, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.query("SELECT id, items, total, payment_method, transaction_type, note, created_at FROM transactions ORDER BY created_at DESC").map_err(|e| e.to_string())?;
    
    let transactions: Vec<Transaction> = rows.into_iter().map(|row| {
        let items_json: String = row.get("items").unwrap_or_default();
        let items: Vec<CartItem> = serde_json::from_str(&items_json).unwrap_or_default();
        Transaction {
            id: row.get("id").unwrap_or_default(),
            items,
            total: row.get("total").unwrap_or(0.0),
            payment_method: row.get("payment_method").unwrap_or_default(),
            transaction_type: row.get("transaction_type").unwrap_or_default(),
            status: "completed".to_string(),
            note: row.get("note"),
            created_at: row.get("created_at").unwrap_or_default(),
        }
    }).collect();
    
    Ok(transactions)
}

#[tauri::command]
pub fn export_to_csv(state: State<DbState>, file_path: String) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.query("SELECT id, sku, name, category, quantity, location, price, last_updated FROM inventory_items").map_err(|e| e.to_string())?;
    
    let mut csv_content = String::from("\u{FEFF}");
    csv_content.push_str("ID;SKU;Ürün Adı;Kategori;Miktar;Konum;Fiyat;Son Güncelleme\n");
    
    for row in rows {
        let id: String = row.get("id").unwrap_or_default();
        let sku: String = row.get("sku").unwrap_or_default();
        let name: String = row.get("name").unwrap_or_default();
        let category: String = row.get("category").unwrap_or_default();
        let quantity: i32 = row.get("quantity").unwrap_or(0);
        let location: String = row.get("location").unwrap_or_default();
        let price: f64 = row.get("price").unwrap_or(0.0);
        let last_updated: String = row.get("last_updated").unwrap_or_default();
        
        csv_content.push_str(&format!(
            "{};{};{};{};{};{};{:.2};{}\n",
            id, sku, name, category, quantity, location, price, last_updated
        ));
    }
    
    std::fs::write(&file_path, csv_content).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_dashboard_stats(state: State<DbState>) -> Result<DashboardStats, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let total_items: i32 = conn.query_first("SELECT COUNT(*) FROM inventory_items").map_err(|e| e.to_string())?.unwrap_or(0);
    let total_quantity: i32 = conn.query_first("SELECT COALESCE(SUM(quantity), 0) FROM inventory_items").map_err(|e| e.to_string())?.unwrap_or(0);
    let low_stock_count: i32 = conn.query_first("SELECT COUNT(*) FROM inventory_items WHERE quantity < 10").map_err(|e| e.to_string())?.unwrap_or(0);
    let total_revenue: f64 = conn.query_first("SELECT COALESCE(SUM(total), 0) FROM transactions").map_err(|e| e.to_string())?.unwrap_or(0.0);
    
    Ok(DashboardStats {
        total_items,
        total_quantity,
        low_stock_count,
        total_revenue,
    })
}

#[tauri::command]
pub fn get_sales_by_date_range(state: State<DbState>, start_date: String, end_date: String) -> Result<Vec<SalesDataPoint>, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let start_dt = format!("{}T00:00:00", start_date);
    let end_dt = format!("{}T23:59:59", end_date);

    let rows: Vec<Row> = conn.exec(
        "SELECT DATE(created_at) as sale_date, COALESCE(SUM(total), 0) as daily_total, COUNT(*) as sale_count FROM transactions WHERE created_at >= ? AND created_at <= ? GROUP BY DATE(created_at) ORDER BY sale_date ASC",
        (&start_dt, &end_dt)
    ).map_err(|e| e.to_string())?;
    
    let sales: Vec<SalesDataPoint> = rows.into_iter().map(|row| {
        SalesDataPoint {
            date: row.get("sale_date").unwrap_or_default(),
            total: row.get("daily_total").unwrap_or(0.0),
            count: row.get("sale_count").unwrap_or(0),
        }
    }).collect();
    
    Ok(sales)
}

#[tauri::command]
pub fn get_transactions_by_date_range(state: State<DbState>, start_date: String, end_date: String) -> Result<Vec<Transaction>, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.exec(
        "SELECT id, items, total, payment_method, transaction_type, note, created_at FROM transactions WHERE SUBSTRING(created_at, 1, 10) >= ? AND SUBSTRING(created_at, 1, 10) <= ? ORDER BY created_at DESC",
        (&start_date, &end_date)
    ).map_err(|e| e.to_string())?;
    
    let transactions: Vec<Transaction> = rows.into_iter().map(|row| {
        let items_json: String = row.get("items").unwrap_or_default();
        let items: Vec<CartItem> = serde_json::from_str(&items_json).unwrap_or_default();
        Transaction {
            id: row.get("id").unwrap_or_default(),
            items,
            total: row.get("total").unwrap_or(0.0),
            payment_method: row.get("payment_method").unwrap_or_default(),
            transaction_type: row.get("transaction_type").unwrap_or_default(),
            status: "completed".to_string(),
            note: row.get("note"),
            created_at: row.get("created_at").unwrap_or_default(),
        }
    }).collect();
    
    Ok(transactions)
}

#[tauri::command]
pub fn get_recent_activities(state: State<DbState>, limit: i32) -> Result<Vec<ActivityLog>, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.exec(
        "SELECT id, action_type, description, item_id, item_name, quantity_change, value, created_at FROM activity_log ORDER BY created_at DESC LIMIT ?",
        (limit,)
    ).map_err(|e| e.to_string())?;
    
    let activities: Vec<ActivityLog> = rows.into_iter().map(|row| {
        ActivityLog {
            id: row.get("id").unwrap_or(0),
            action_type: row.get("action_type").unwrap_or_default(),
            description: row.get("description").unwrap_or_default(),
            item_id: row.get("item_id"),
            item_name: row.get("item_name"),
            quantity_change: row.get("quantity_change"),
            value: row.get("value"),
            created_at: row.get("created_at").unwrap_or_default(),
        }
    }).collect();
    
    Ok(activities)
}

#[tauri::command]
pub fn log_activity(
    state: State<DbState>,
    action_type: String,
    description: String,
    item_id: Option<String>,
    item_name: Option<String>,
    quantity_change: Option<i32>,
    value: Option<f64>,
) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();
    
    conn.exec_drop(
        "INSERT INTO activity_log (action_type, description, item_id, item_name, quantity_change, value, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        (&action_type, &description, &item_id, &item_name, quantity_change, value, &now),
    ).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
pub fn get_category_stats(state: State<DbState>) -> Result<Vec<CategoryStats>, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.query(
        "SELECT category, COUNT(*) as count, COALESCE(SUM(quantity), 0) as total_qty, COALESCE(SUM(price * quantity), 0) as total_val FROM inventory_items GROUP BY category ORDER BY count DESC"
    ).map_err(|e| e.to_string())?;
    
    let stats: Vec<CategoryStats> = rows.into_iter().map(|row| {
        CategoryStats {
            category: row.get("category").unwrap_or_default(),
            count: row.get("count").unwrap_or(0),
            total_quantity: row.get("total_qty").unwrap_or(0),
            total_value: row.get("total_val").unwrap_or(0.0),
        }
    }).collect();
    
    Ok(stats)
}

#[tauri::command]
pub fn import_from_csv(state: State<DbState>, file_path: String) -> Result<i32, String> {
    let content = std::fs::read_to_string(&file_path).map_err(|e| e.to_string())?;
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();
    
    let mut imported = 0;
    for (idx, line) in content.lines().enumerate() {
        if idx == 0 { continue; }
        if line.trim().is_empty() { continue; }
        
        let parts: Vec<&str> = line.split(';').collect();
        if parts.len() < 6 { continue; }
        
        let id = uuid::Uuid::new_v4().to_string();
        let sku = parts.get(1).unwrap_or(&"").trim();
        let name = parts.get(2).unwrap_or(&"").trim();
        let category = parts.get(3).unwrap_or(&"General").trim();
        let quantity: i32 = parts.get(4).unwrap_or(&"0").trim().parse().unwrap_or(0);
        let price: f64 = parts.get(6).unwrap_or(&"0").trim().replace(",", ".").parse().unwrap_or(0.0);
        let location = parts.get(5).unwrap_or(&"").trim();
        
        if sku.is_empty() || name.is_empty() { continue; }
        
        let result = conn.exec_drop(
            "INSERT INTO inventory_items (id, sku, name, category, quantity, location, price, last_updated) VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON DUPLICATE KEY UPDATE name=VALUES(name), category=VALUES(category), quantity=VALUES(quantity), location=VALUES(location), price=VALUES(price), last_updated=VALUES(last_updated)",
            (&id, sku, name, category, quantity, location, price, &now),
        );
        
        if result.is_ok() {
            imported += 1;
        }
    }
    
    Ok(imported)
}

#[tauri::command]
pub fn clear_database(state: State<DbState>) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    conn.query_drop("DELETE FROM inventory_items").map_err(|e| e.to_string())?;
    conn.query_drop("DELETE FROM transactions").map_err(|e| e.to_string())?;
    conn.query_drop("DELETE FROM activity_log").map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
pub fn apply_price_change_by_category(state: State<DbState>, category: String, percentage: f64) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();
    let multiplier = 1.0 + (percentage / 100.0);
    
    if category == "HEPSİ" || category == "TÜMÜ" {
        conn.exec_drop(
            "UPDATE inventory_items SET price = price * ?, last_updated = ?",
            (multiplier, &now)
        ).map_err(|e| e.to_string())?;
    } else {
        conn.exec_drop(
            "UPDATE inventory_items SET price = price * ?, last_updated = ? WHERE category = ?",
            (multiplier, &now, &category)
        ).map_err(|e| e.to_string())?;
    }
    
    Ok(())
}

#[tauri::command]
pub fn seed_database(state: State<DbState>) -> Result<String, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();

    // Clear existing data
    conn.query_drop("DELETE FROM inventory_items").map_err(|e| e.to_string())?;
    conn.query_drop("DELETE FROM transactions").map_err(|e| e.to_string())?;
    conn.query_drop("DELETE FROM activity_log").map_err(|e| e.to_string())?;

    let categories = ["Elektronik", "Giyim", "Gıda", "Kırtasiye", "Aksesuar"];
    
    for i in 1..=20 {
        let id = uuid::Uuid::new_v4().to_string();
        let sku = format!("MOCK-{:03}", i);
        let name = format!("Numune Ürün {}", i);
        let category = categories[i % categories.len()];
        let quantity = ((i * 5) % 100) as i32;
        let price = (i as f64) * 15.0 + 10.0;
        let cost_price = price * 0.6;
        
        conn.exec_drop(
            "INSERT INTO inventory_items (id, sku, name, category, quantity, location, price, cost_price, image, description, ai_tags, last_updated, currency) VALUES (:id, :sku, :name, :category, :quantity, :location, :price, :cost_price, :image, :description, :ai_tags, :last_updated, :currency)",
            params! {
                "id" => &id,
                "sku" => &sku,
                "name" => &name,
                "category" => category,
                "quantity" => quantity,
                "location" => "Raf A-1",
                "price" => price,
                "cost_price" => cost_price,
                "image" => "",
                "description" => "Otomatik oluşturulan veri",
                "ai_tags" => "[\"mock\", \"auto\"]",
                "last_updated" => &now,
                "currency" => "TL",
            },
        ).map_err(|e| e.to_string())?;
    }

    for i in 0..200 {
        let id = uuid::Uuid::new_v4().to_string();
        let days_ago = (i % 180) as i64;
        let t_date = (chrono::Utc::now() - chrono::Duration::days(days_ago)).to_rfc3339();
        
        let is_return = i % 12 == 0;
        let base_total = ((i % 50) as f64 * 15.0) + 50.0;
        let total = if is_return { -base_total } else { base_total };
        let tx_type = if is_return { "RETURN" } else { "SALE" };
        let payment_methods = ["Nakit", "Kredi Kartı", "Veresiye"];
        let payment_method = payment_methods[i % 3];

        conn.exec_drop(
            "INSERT INTO transactions (id, items, total, payment_method, transaction_type, note, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            (&id, "[]", total, payment_method, tx_type, "Otomatik Veri", &t_date),
        ).map_err(|e| e.to_string())?;
    }

    Ok("Veritabanı TL para birimi ile başarıyla sıfırlandı ve yeniden oluşturuldu.".to_string())
}

#[derive(serde::Deserialize)]
pub struct TransactionUpdate {
    pub payment_method: Option<String>,
    pub note: Option<String>,
}

#[tauri::command]
pub fn update_transaction(state: State<DbState>, id: String, updates: TransactionUpdate) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    if let Some(pm) = updates.payment_method {
        conn.exec_drop("UPDATE transactions SET payment_method = ? WHERE id = ?", (&pm, &id)).map_err(|e| e.to_string())?;
    }
    
    if let Some(n) = updates.note {
        conn.exec_drop("UPDATE transactions SET note = ? WHERE id = ?", (&n, &id)).map_err(|e| e.to_string())?;
    }
    
    Ok(())
}

// ==================== USER AUTHENTICATION COMMANDS ====================

#[tauri::command]
pub fn login(state: State<DbState>, username: String, password: String) -> Result<User, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.exec(
        "SELECT id, username, password_hash, display_name, role, created_at, last_login FROM users WHERE username = ?",
        (&username,)
    ).map_err(|e| e.to_string())?;

    match rows.into_iter().next() {
        Some(row) => {
            let id: String = row.get("id").unwrap_or_default();
            let uname: String = row.get("username").unwrap_or_default();
            let password_hash: String = row.get("password_hash").unwrap_or_default();
            let display_name: String = row.get("display_name").unwrap_or_default();
            let role: String = row.get("role").unwrap_or_default();
            let created_at: String = row.get("created_at").unwrap_or_default();
            
            let is_valid = if password_hash == "admin123_hashed" {
                password == "admin123"
            } else {
                password_hash == password
            };

            if !is_valid {
                return Err("Hatalı şifre".to_string());
            }

            let now = chrono::Utc::now().to_rfc3339();
            conn.exec_drop("UPDATE users SET last_login = ? WHERE id = ?", (&now, &id)).map_err(|e| e.to_string())?;

            Ok(User {
                id,
                username: uname,
                display_name,
                role,
                created_at,
                last_login: Some(now),
            })
        }
        None => Err("Kullanıcı bulunamadı".to_string()),
    }
}

#[tauri::command]
pub fn get_all_users(state: State<DbState>) -> Result<Vec<User>, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let rows: Vec<Row> = conn.query("SELECT id, username, display_name, role, created_at, last_login FROM users ORDER BY created_at").map_err(|e| e.to_string())?;
    
    let users: Vec<User> = rows.into_iter().map(|row| {
        User {
            id: row.get("id").unwrap_or_default(),
            username: row.get("username").unwrap_or_default(),
            display_name: row.get("display_name").unwrap_or_default(),
            role: row.get("role").unwrap_or_default(),
            created_at: row.get("created_at").unwrap_or_default(),
            last_login: row.get("last_login"),
        }
    }).collect();

    Ok(users)
}

#[tauri::command]
pub fn create_user(state: State<DbState>, request: CreateUserRequest) -> Result<User, String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let exists: i32 = conn.exec_first(
        "SELECT COUNT(*) FROM users WHERE username = ?",
        (&request.username,)
    ).map_err(|e| e.to_string())?.unwrap_or(0);

    if exists > 0 {
        return Err("Bu kullanıcı adı zaten kullanılıyor".to_string());
    }

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    
    conn.exec_drop(
        "INSERT INTO users (id, username, password_hash, display_name, role, created_at) VALUES (?, ?, ?, ?, ?, ?)",
        (&id, &request.username, &request.password, &request.display_name, &request.role, &now),
    ).map_err(|e| e.to_string())?;

    Ok(User {
        id,
        username: request.username,
        display_name: request.display_name,
        role: request.role,
        created_at: now,
        last_login: None,
    })
}

#[tauri::command]
pub fn update_user(state: State<DbState>, id: String, updates: UpdateUserRequest) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    if let Some(ref username) = updates.username {
        let existing: i32 = conn.exec_first(
            "SELECT COUNT(*) FROM users WHERE username = ? AND id != ?",
            (username, &id)
        ).map_err(|e| e.to_string())?.unwrap_or(0);
        
        if existing > 0 {
            return Err("Bu kullanıcı adı zaten kullanılıyor".to_string());
        }
        
        conn.exec_drop("UPDATE users SET username = ? WHERE id = ?", (username, &id)).map_err(|e| e.to_string())?;
    }
    
    if let Some(display_name) = updates.display_name {
        conn.exec_drop("UPDATE users SET display_name = ? WHERE id = ?", (&display_name, &id)).map_err(|e| e.to_string())?;
    }

    if let Some(role) = updates.role {
        conn.exec_drop("UPDATE users SET role = ? WHERE id = ?", (&role, &id)).map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub fn delete_user(state: State<DbState>, id: String) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    let admin_count: i32 = conn.query_first("SELECT COUNT(*) FROM users WHERE role = 'admin'").map_err(|e| e.to_string())?.unwrap_or(0);
    let is_admin: i32 = conn.exec_first("SELECT COUNT(*) FROM users WHERE id = ? AND role = 'admin'", (&id,)).map_err(|e| e.to_string())?.unwrap_or(0);

    if is_admin > 0 && admin_count <= 1 {
        return Err("Son admin kullanıcısı silinemez".to_string());
    }

    conn.exec_drop("DELETE FROM users WHERE id = ?", (&id,)).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn change_password(state: State<DbState>, id: String, new_password: String) -> Result<(), String> {
    let pool = state.0.lock().map_err(|e| e.to_string())?;
    let mut conn = pool.get_conn().map_err(|e| e.to_string())?;
    
    conn.exec_drop("UPDATE users SET password_hash = ? WHERE id = ?", (&new_password, &id)).map_err(|e| e.to_string())?;
    Ok(())
}
