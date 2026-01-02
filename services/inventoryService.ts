import { InventoryItem, CartItem, Transaction, DashboardStats } from '../types';
import { isTauri, tauriInvoke, saveFileDialog } from './tauriService';

// Empty array for web development fallback - no mock data
const MOCK_DATA: InventoryItem[] = [];

class InventoryService {
  private items: InventoryItem[] = [...MOCK_DATA];
  private transactions: Transaction[] = [];

  async getAllItems(): Promise<InventoryItem[]> {
    if (isTauri()) {
      try {
        const result = await tauriInvoke<InventoryItem[]>('get_all_items');
        return result || [];
      } catch (error) {
        console.error('Tauri getAllItems failed:', error);
        return [];
      }
    }
    // Fallback for web development
    return new Promise((resolve) => {
      setTimeout(() => resolve([...this.items]), 100);
    });
  }

  async getItemBySku(sku: string): Promise<InventoryItem | undefined> {
    if (isTauri()) {
      try {
        return await tauriInvoke<InventoryItem | null>('get_item_by_sku', { sku }) || undefined;
      } catch (error) {
        console.error('Tauri getItemBySku failed:', error);
        return undefined;
      }
    }
    return this.items.find(i => i.sku === sku);
  }

  async addItem(item: InventoryItem): Promise<void> {
    if (isTauri()) {
      try {
        await tauriInvoke('add_item', { item });
        return;
      } catch (error) {
        console.error('Tauri addItem failed:', error);
        throw error;
      }
    }
    this.items.push(item);
  }

  async updateItem(updatedItem: InventoryItem): Promise<void> {
    if (isTauri()) {
      try {
        await tauriInvoke('update_item', { item: updatedItem });
        return;
      } catch (error) {
        console.error('Tauri updateItem failed:', error);
        throw error;
      }
    }
    const index = this.items.findIndex(i => i.id === updatedItem.id);
    if (index !== -1) {
      this.items[index] = { ...updatedItem, lastUpdated: new Date().toISOString() };
    }
  }

  async deleteItem(sku: string): Promise<void> {
    if (isTauri()) {
      try {
        await tauriInvoke('delete_item', { sku });
        return;
      } catch (error) {
        console.error('Tauri deleteItem failed:', error);
        throw error;
      }
    }
    this.items = this.items.filter(i => i.sku !== sku);
  }

  async updateQuantity(sku: string, delta: number): Promise<InventoryItem | undefined> {
    if (isTauri()) {
      try {
        return await tauriInvoke<InventoryItem | null>('update_quantity', { sku, delta }) || undefined;
      } catch (error) {
        console.error('Tauri updateQuantity failed:', error);
        return undefined;
      }
    }
    const idx = this.items.findIndex(i => i.sku === sku);
    if (idx !== -1) {
      this.items[idx] = {
        ...this.items[idx],
        quantity: Math.max(0, this.items[idx].quantity + delta),
        lastUpdated: new Date().toISOString()
      };
      return this.items[idx];
    }
    return undefined;
  }

  async processSale(cartItems: CartItem[], paymentMethod: string, transactionType: string, note: string = ''): Promise<boolean> {
    console.log('[inventoryService] processSale called, isTauri:', isTauri());
    if (isTauri()) {
      try {
        console.log('[inventoryService] Using Tauri backend for processSale');
        await tauriInvoke('process_sale', { cartItems, paymentMethod, transactionType, note });
        return true;
      } catch (error) {
        console.error('Tauri processSale failed:', error);
        return false;
      }
    }
    console.log('[inventoryService] Using WEB FALLBACK for processSale');
    // Web fallback
    let total = 0;
    for (const item of cartItems) {
      const qtyChange = transactionType === 'RETURN' ? (item.cartQuantity || 1) : -(item.cartQuantity || 1);
      await this.updateQuantity(item.sku, qtyChange);
      total += item.price * (item.cartQuantity || 1);
    }

    if (transactionType === 'RETURN') total = -total;

    // Record Transaction locally for Web Mode
    const newTransaction: Transaction = {
      id: Math.random().toString(36).substr(2, 9),
      items: cartItems,
      total: total,
      paymentMethod,
      transactionType,
      status: 'completed',
      note,
      createdAt: new Date().toISOString()
    };
    if (!this.transactions) this.transactions = [];
    this.transactions.unshift(newTransaction);

    return true;
  }

  async getTransactions(): Promise<Transaction[]> {
    if (isTauri()) {
      try {
        return await tauriInvoke<Transaction[]>('get_transactions') || [];
      } catch (error) {
        console.error('Tauri getTransactions failed:', error);
        return [];
      }
    }
    // Web Fallback
    return [...(this.transactions || [])];
  }

  async updateTransaction(id: string, updates: { paymentMethod?: string; note?: string }): Promise<void> {
    if (isTauri()) {
      try {
        await tauriInvoke('update_transaction', { id, updates });
        return;
      } catch (error) {
        console.error('Tauri updateTransaction failed:', error);
        throw error;
      }
    }
    // Web Fallback
    const idx = this.transactions.findIndex(t => t.id === id);
    if (idx !== -1) {
      if (updates.paymentMethod) this.transactions[idx].paymentMethod = updates.paymentMethod;
      if (updates.note !== undefined) this.transactions[idx].note = updates.note;
    }
  }

  async getTransactionsByDateRange(startDate: string, endDate: string): Promise<Transaction[]> {
    if (isTauri()) {
      try {
        return await tauriInvoke<Transaction[]>('get_transactions_by_date_range', { startDate, endDate }) || [];
      } catch (error) {
        console.error('Tauri getTransactionsByDateRange failed:', error);
        return [];
      }
    }
    // Web Mock Filtering
    const start = new Date(startDate).getTime();
    const end = new Date(endDate).getTime();
    return (this.transactions || []).filter(t => {
      const tDate = new Date(t.createdAt).getTime();
      return tDate >= start && tDate <= end;
    });
  }

  async getDashboardStats(): Promise<DashboardStats> {
    if (isTauri()) {
      try {
        return await tauriInvoke<DashboardStats>('get_dashboard_stats');
      } catch (error) {
        console.error('Tauri getDashboardStats failed:', error);
        // Fallback to empty stats or rethrow?
        // Let's return empty stats to prevent crash
        return { totalItems: 0, totalQuantity: 0, lowStockCount: 0, totalRevenue: 0 };
      }
    }

    // Web Fallback Calculation
    const totalItems = this.items.length;
    const totalQuantity = this.items.reduce((acc, i) => acc + i.quantity, 0);
    const lowStockCount = this.items.filter(i => i.quantity < 10).length;
    const totalRevenue = (this.transactions || []).reduce((acc, t) => acc + t.total, 0);

    return { totalItems, totalQuantity, lowStockCount, totalRevenue };
  }

  async seedDatabase(): Promise<string> {
    if (isTauri()) {
      try {
        return await tauriInvoke<string>('seed_database');
      } catch (error) {
        console.error('Seed failed:', error);
        throw error;
      }
    }

    // Web Fallback: Generate Mock Data locally
    this.items = [];
    this.transactions = [];

    const categories = ["Elektronik", "Giyim", "Gıda", "Kırtasiye", "Aksesuar"];
    const now = new Date();

    // 1. Generate Items
    for (let i = 1; i <= 20; i++) {
      const price = Math.floor(Math.random() * 100) + 10;
      this.items.push({
        id: Math.random().toString(36).substr(2, 9),
        sku: `MOCK-${i.toString().padStart(3, '0')}`,
        name: `Numune Ürün ${i} (Web)`,
        category: categories[i % categories.length],
        quantity: Math.floor(Math.random() * 100),
        price: price,
        costPrice: price * 0.6,
        location: 'Raf Web-1',
        lastUpdated: now.toISOString(),
        image: '',
        description: 'Web tarayıcı mock verisi',
        aiTags: ['mock', 'web'],
        currency: 'TL'
      });
    }

    // 2. Generate Transactions - 200 transactions over 6 months (180 days)
    for (let i = 0; i < 200; i++) {
      const daysAgo = i % 180; // Spread over 6 months
      const tDate = new Date(now);
      tDate.setDate(tDate.getDate() - daysAgo);

      const isReturn = i % 12 === 0; // ~8% returns
      const total = ((i % 50) * 15) + 50; // Varying amounts 50-800

      this.transactions.push({
        id: Math.random().toString(36).substr(2, 9),
        items: [],
        total: isReturn ? -total : total,
        paymentMethod: ['Nakit', 'Kredi Kartı', 'Veresiye'][i % 3],
        transactionType: isReturn ? 'RETURN' : 'SALE',
        status: 'completed',
        note: 'Otomatik Web Verisi',
        createdAt: tDate.toISOString()
      });
    }

    this.transactions.sort((a, b) => new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime());

    return "Web: Mock veriler ve işlem geçmişi başarıyla oluşturuldu.";
  }

  async generatePdfLabel(item: InventoryItem): Promise<void> {
    alert(`[Simulated] Generated PDF Label for ${item.sku}`);
  }

  async exportToExcel(): Promise<void> {
    if (isTauri()) {
      try {
        const filePath = await saveFileDialog('inventory_export.csv');
        if (filePath) {
          await tauriInvoke('export_to_csv', { filePath });
          alert('Export completed successfully!');
          return;
        }
      } catch (error) {
        console.error('Tauri export failed:', error);
      }
    }

    // Fallback for web - browser download
    const items = await this.getAllItems();
    const headers = ['ID', 'SKU', 'Name', 'Category', 'Quantity', 'Price', 'Location', 'Last Updated'];
    const rows = items.map(i => [
      i.id, i.sku, `"${i.name}"`, i.category, i.quantity, i.price, i.location, i.lastUpdated
    ]);
    const csvContent = "data:text/csv;charset=utf-8," + headers.join(",") + "\n" + rows.map(e => e.join(",")).join("\n");
    const encodedUri = encodeURI(csvContent);
    const link = document.createElement("a");
    link.setAttribute("href", encodedUri);
    link.setAttribute("download", "inventory_export.csv");
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
  }

  async clearDatabase(): Promise<void> {
    if (isTauri()) {
      try {
        await tauriInvoke('clear_database');
        return;
      } catch (error) {
        console.error('Clear DB failed:', error);
        throw error;
      }
    }

    // Web Fallback
    this.items = [];
    this.transactions = [];
  }

  async applyPriceChangeByCategory(category: string, percentage: number): Promise<void> {
    if (isTauri()) {
      try {
        await tauriInvoke('apply_price_change_by_category', { category, percentage });
        return;
      } catch (error) {
        console.error('Price update failed:', error);
        throw error;
      }
    }

    // Web Fallback
    const multiplier = 1.0 + (percentage / 100.0);
    this.items.forEach(item => {
      if (category === 'HEPSİ' || category === 'TÜMÜ' || item.category === category) {
        item.price = Number((item.price * multiplier).toFixed(2));
        item.lastUpdated = new Date().toISOString();
      }
    });
  }
  async importFromCsv(csvContent: string): Promise<string> {
    if (isTauri()) {
      try {
        return await tauriInvoke<string>('import_from_csv', { csvContent });
      } catch (error) {
        console.error('Import failed:', error);
        throw error;
      }
    }
    // Web Fallback
    return "Web: İçe aktarma simülasyonu başarılı.";
  }
}

export const inventoryService = new InventoryService();