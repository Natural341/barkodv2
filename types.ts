export enum ViewState {
  DASHBOARD = 'DASHBOARD',
  INVENTORY = 'INVENTORY',
  POS = 'POS',
  SETTINGS = 'SETTINGS',
  TRANSACTIONS = 'TRANSACTIONS',
  DATABASE = 'DATABASE',
  CREDIT = 'CREDIT',
  USERS = 'USERS'
}

export type UserRole = 'admin' | 'user';

export interface User {
  id: string;
  username: string;
  displayName: string;
  role: UserRole;
  createdAt: string;
  lastLogin?: string;
}

export interface InventoryItem {
  id: string;
  sku: string;
  name: string;
  category: string;
  quantity: number;
  location: string;
  price: number;
  costPrice?: number; // New field
  image?: string;
  lastUpdated: string;
  description?: string;
  aiTags?: string[];
  currency?: string;
}

export interface CartItem extends InventoryItem {
  cartId: string;
  cartQuantity: number;
}

export interface Transaction {
  id: string;
  items: CartItem[];
  total: number;
  paymentMethod: string;
  transactionType: string; // 'SALE' | 'RETURN'
  status: string;
  note?: string;
  createdAt: string;
}

export interface DashboardStats {
  totalItems: number;
  totalQuantity: number;
  lowStockCount: number;
  totalRevenue: number;
}