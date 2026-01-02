import React, { useState, useEffect } from 'react';
import { inventoryService } from '../services/inventoryService';
import { isTauri, tauriInvoke, saveFileDialog } from '../services/tauriService';

interface DbStats {
    itemCount: number;
    totalQuantity: number;
    totalValue: number;
}

const Settings: React.FC = () => {
    // Currency State
    const [currency, setCurrency] = useState<string>(localStorage.getItem('app_currency') || 'TL');

    // Stats State
    const [dbStats, setDbStats] = useState<DbStats>({ itemCount: 0, totalQuantity: 0, totalValue: 0 });

    // UI State
    const [isLoading, setIsLoading] = useState(false);
    const [importStatus, setImportStatus] = useState<string>('');
    const [isDeleteModalOpen, setIsDeleteModalOpen] = useState(false);

    useEffect(() => {
        loadDbStats();
    }, []);

    const handleCurrencyChange = (newCurrency: string) => {
        setCurrency(newCurrency);
        localStorage.setItem('app_currency', newCurrency);
    };

    const loadDbStats = async () => {
        try {
            const items = await inventoryService.getAllItems();
            const totalQuantity = items.reduce((acc, i) => acc + i.quantity, 0);
            const totalValue = items.reduce((sum, item) => sum + (item.price * item.quantity), 0);

            setDbStats({
                itemCount: items.length,
                totalQuantity,
                totalValue
            });
        } catch (error) {
            console.error('Hata:', error);
        }
    };

    const formatCurrency = (value: number) => {
        return new Intl.NumberFormat('tr-TR', {
            style: 'currency',
            currency: currency === 'TL' ? 'TRY' : currency,
            minimumFractionDigits: 2
        }).format(value);
    };

    const handleExport = () => {
        inventoryService.exportToExcel();
    };

    const handleImport = async () => {
        setImportStatus('');
        setIsLoading(true);
        // Implement import logic or call service if available
        // For now, simulate or use basic browser upload if not in Tauri
        if (!isTauri()) {
            const input = document.createElement('input');
            input.type = 'file';
            input.accept = '.csv';
            input.onchange = async (e: any) => {
                const file = e.target.files[0];
                if (file) {
                    const reader = new FileReader();
                    reader.onload = async (evt) => {
                        const csvText = evt.target?.result as string;
                        try {
                            await inventoryService.importFromCsv(csvText); // Assuming this method exists or we add it
                            setImportStatus('✅ İçe aktarma başarılı!');
                            loadDbStats();
                        } catch (err) {
                            setImportStatus(`❌ Hata: ${err}`);
                        } finally {
                            setIsLoading(false);
                        }
                    };
                    reader.readAsText(file);
                } else {
                    setIsLoading(false);
                }
            };
            input.click();
        } else {
            // Tauri import logic
            try {
                // Should invoke a command or use dialog to get path
                // For simplicity here, sticking to web flow or specific tauri command if implemented
                const result = await inventoryService.importFromCsv(""); // Placeholder
                setImportStatus(result);
                loadDbStats();
            } catch (error) {
                setImportStatus(`❌ ${error}`);
            } finally {
                setIsLoading(false);
            }
        }
    };

    const handleClearDatabase = async () => {
        setIsLoading(true);
        try {
            await inventoryService.clearDatabase();
            setDbStats({ itemCount: 0, totalQuantity: 0, totalValue: 0 });
            setImportStatus('✅ Veritabanı temizlendi.');
            setIsDeleteModalOpen(false);
        } catch (error) {
            setImportStatus(`❌ Hata: ${error}`);
        } finally {
            setIsLoading(false);
        }
    };

    return (
        <div className="p-6 h-full bg-gray-50 dark:bg-black overflow-y-auto relative">
            <div className="flex justify-between items-start mb-6">
                <div>
                    <h1 className="text-2xl font-black text-gray-900 dark:text-white">Ayarlar</h1>
                    <p className="text-gray-500 dark:text-zinc-500 text-sm mt-1">Yapılandırma ve veri yönetimi</p>
                </div>

                {/* Currency Selector */}
                <div className="flex items-center gap-2 bg-white dark:bg-zinc-900 border border-gray-200 dark:border-zinc-800 rounded-lg p-1.5">
                    <span className="text-xs font-bold text-gray-500 dark:text-zinc-500 px-2 uppercase">Para Birimi:</span>
                    {['TL', 'USD', 'EUR', 'GBP'].map(c => (
                        <button
                            key={c}
                            onClick={() => handleCurrencyChange(c)}
                            className={`px-3 py-1.5 rounded-md text-xs font-bold transition-all ${currency === c
                                ? 'bg-black dark:bg-white text-white dark:text-black shadow-sm'
                                : 'text-gray-500 hover:bg-gray-100 dark:hover:bg-zinc-800'
                                }`}
                        >
                            {c}
                        </button>
                    ))}
                </div>
            </div>

            <div className="max-w-2xl space-y-6">
                {/* Database Stats */}
                <div>
                    <h3 className="text-sm font-bold text-gray-500 dark:text-zinc-500 uppercase mb-3">Veritabanı Durumu</h3>
                    <div className="grid grid-cols-3 gap-4">
                        <div className="bg-white dark:bg-zinc-900 border border-gray-200 dark:border-zinc-800 rounded-xl p-4 text-center">
                            <div className="text-2xl font-black text-gray-900 dark:text-white">{dbStats.itemCount}</div>
                            <div className="text-xs text-gray-500 dark:text-zinc-500 mt-1">Stok Kartı (Çeşit)</div>
                        </div>
                        <div className="bg-white dark:bg-zinc-900 border border-gray-200 dark:border-zinc-800 rounded-xl p-4 text-center">
                            <div className="text-2xl font-black text-gray-900 dark:text-white">{dbStats.totalQuantity}</div>
                            <div className="text-xs text-gray-500 dark:text-zinc-500 mt-1">Toplam Ürün Adedi</div>
                        </div>
                        <div className="bg-white dark:bg-zinc-900 border border-gray-200 dark:border-zinc-800 rounded-xl p-4 text-center">
                            <div className="text-2xl font-black text-green-600">{formatCurrency(dbStats.totalValue)}</div>
                            <div className="text-xs text-gray-500 dark:text-zinc-500 mt-1">Toplam Stok Değeri</div>
                        </div>
                    </div>
                </div>

                {/* Export */}
                <div className="bg-white dark:bg-zinc-900 border border-gray-200 dark:border-zinc-800 rounded-xl p-5">
                    <div className="flex items-center justify-between">
                        <div>
                            <div className="font-bold text-gray-900 dark:text-white">Dışa Aktar</div>
                            <p className="text-gray-500 dark:text-zinc-500 text-sm mt-1">Tüm verileri CSV olarak indir</p>
                        </div>
                        <button
                            onClick={handleExport}
                            className="bg-black dark:bg-white text-white dark:text-black px-5 py-2.5 rounded-lg font-bold text-sm hover:opacity-90 transition-all"
                        >
                            İndir
                        </button>
                    </div>
                </div>

                {/* Import */}
                <div className="bg-white dark:bg-zinc-900 border border-gray-200 dark:border-zinc-800 rounded-xl p-5">
                    <div className="flex items-center justify-between">
                        <div>
                            <div className="font-bold text-gray-900 dark:text-white">İçe Aktar</div>
                            <p className="text-gray-500 dark:text-zinc-500 text-sm mt-1">CSV dosyasından ürün yükle</p>
                        </div>
                        <button
                            onClick={handleImport}
                            disabled={isLoading}
                            className="bg-blue-600 text-white px-5 py-2.5 rounded-lg font-bold text-sm hover:bg-blue-700 transition-all disabled:opacity-50"
                        >
                            {isLoading ? 'Yükleniyor...' : 'Dosya Seç'}
                        </button>
                    </div>
                    {importStatus && (
                        <div className={`mt-3 text-sm ${importStatus.includes('✅') ? 'text-green-600' : importStatus.includes('❌') ? 'text-red-500' : 'text-gray-500'}`}>
                            {importStatus}
                        </div>
                    )}
                </div>

                {/* Developer Tools */}
                <div className="bg-white dark:bg-zinc-900 border border-gray-200 dark:border-zinc-800 rounded-xl p-5">
                    <div className="flex items-center justify-between">
                        <div>
                            <div className="font-bold text-gray-900 dark:text-white">Yapay Veri Üret</div>
                            <p className="text-gray-500 dark:text-zinc-500 text-sm mt-1">Test için rastgele ürün ve satış verisi ekle</p>
                        </div>
                        <button
                            onClick={async () => {
                                setIsLoading(true);
                                try {
                                    const msg = await inventoryService.seedDatabase();
                                    setImportStatus(`✅ ${msg}`);
                                    loadDbStats();
                                } catch (e) {
                                    setImportStatus(`❌ Hata: ${e}`);
                                } finally {
                                    setIsLoading(false);
                                }
                            }}
                            disabled={isLoading}
                            className="bg-gray-800 text-white px-5 py-2.5 rounded-lg font-bold text-sm hover:bg-gray-700 transition-all disabled:opacity-50"
                        >
                            Veri Üret
                        </button>
                    </div>
                </div>

                {/* Danger Zone */}
                <div className="bg-red-50 dark:bg-red-900/10 border border-red-200 dark:border-red-900 rounded-xl p-5">
                    <div className="flex items-center justify-between">
                        <div>
                            <div className="font-bold text-red-600 dark:text-red-400">Verileri Sıfırla</div>
                            <p className="text-red-400 dark:text-red-500/70 text-sm mt-1">Tüm ürün ve satış geçmişini kalıcı olarak siler</p>
                        </div>
                        <button
                            onClick={() => setIsDeleteModalOpen(true)}
                            disabled={isLoading}
                            className="bg-red-600 text-white px-5 py-2.5 rounded-lg font-bold text-sm hover:bg-red-700 transition-all disabled:opacity-50"
                        >
                            Verileri Sil
                        </button>
                    </div>
                </div>
            </div>

            {/* Custom Modal Overlay */}
            {isDeleteModalOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm p-4">
                    <div className="bg-white dark:bg-zinc-900 border border-gray-200 dark:border-zinc-700 rounded-2xl shadow-2xl max-w-md w-full p-8 transform transition-all scale-100">
                        <div className="flex flex-col items-center text-center">
                            <div className="w-16 h-16 bg-red-100 dark:bg-red-900/30 rounded-full flex items-center justify-center mb-6">
                                <svg xmlns="http://www.w3.org/2000/svg" className="h-8 w-8 text-red-600 dark:text-red-500" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
                                </svg>
                            </div>

                            <h3 className="text-xl font-black text-gray-900 dark:text-white mb-2">
                                EMİN MİSİNİZ?
                            </h3>

                            <p className="text-gray-500 dark:text-zinc-400 text-sm mb-8 leading-relaxed">
                                Bu işlem geri alınamaz. Tüm ürün veritabanı, stok bilgileri ve satış geçmişi
                                <span className="font-bold text-red-500"> KALICI OLARAK SİLİNECEKTİR.</span>
                            </p>

                            <div className="flex w-full gap-3">
                                <button
                                    onClick={() => setIsDeleteModalOpen(false)}
                                    className="flex-1 px-5 py-3 rounded-xl font-bold text-sm border border-gray-200 dark:border-zinc-700 text-gray-700 dark:text-zinc-300 hover:bg-gray-50 dark:hover:bg-zinc-800 transition-colors"
                                >
                                    İptal
                                </button>
                                <button
                                    onClick={handleClearDatabase}
                                    className="flex-1 px-5 py-3 rounded-xl font-bold text-sm bg-red-600 text-white hover:bg-red-700 transition-colors shadow-lg shadow-red-500/30"
                                >
                                    Evet, Hepsini Sil
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            )}
        </div>
    );
};

export default Settings;