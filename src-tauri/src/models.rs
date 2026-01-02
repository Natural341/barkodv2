use serde::{Deserialize, Serialize};

/// Inventory item model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub category: String,
    pub quantity: i32,
    pub location: String,
    pub price: f64,
    #[serde(rename = "costPrice")]
    pub cost_price: Option<f64>,
    pub image: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "aiTags")]
    pub ai_tags: Option<Vec<String>>,
    #[serde(rename = "lastUpdated")]
    pub last_updated: String,
    pub currency: Option<String>,
}

/// Cart item for processing sales
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub id: String,
    pub sku: String,
    pub name: String,
    #[serde(rename = "cartQuantity")]
    pub cart_quantity: i32,
    pub price: f64,
}

/// Transaction record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub items: Vec<CartItem>,
    pub total: f64,
    #[serde(rename = "paymentMethod")]
    pub payment_method: String, // 'CASH', 'CARD', 'CREDIT'
    #[serde(rename = "transactionType")]
    pub transaction_type: String, // 'SALE', 'RETURN'
    pub status: String,
    pub note: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

/// Dashboard statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    #[serde(rename = "totalItems")]
    pub total_items: i32,
    #[serde(rename = "totalQuantity")]
    pub total_quantity: i32,
    #[serde(rename = "lowStockCount")]
    pub low_stock_count: i32,
    #[serde(rename = "totalRevenue")]
    pub total_revenue: f64,
}

/// Sales data point for charts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesDataPoint {
    pub date: String,
    pub total: f64,
    pub count: i32,
}

/// Category statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryStats {
    pub category: String,
    pub count: i32,
    #[serde(rename = "totalQuantity")]
    pub total_quantity: i32,
    #[serde(rename = "totalValue")]
    pub total_value: f64,
}

/// Activity log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityLog {
    pub id: i64,
    #[serde(rename = "actionType")]
    pub action_type: String,
    pub description: String,
    #[serde(rename = "itemId")]
    pub item_id: Option<String>,
    #[serde(rename = "itemName")]
    pub item_name: Option<String>,
    #[serde(rename = "quantityChange")]
    pub quantity_change: Option<i32>,
    pub value: Option<f64>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

/// User model for authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub role: String, // "admin" or "user"
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "lastLogin")]
    pub last_login: Option<String>,
}

/// Create user request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub role: String,
}

/// Update user request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub username: Option<String>,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    pub role: Option<String>,
}
