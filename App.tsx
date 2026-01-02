import React, { useState, useEffect } from 'react';
import { ViewState } from './types';
import Sidebar from './components/Sidebar';
import Dashboard from './components/Dashboard';
import InventoryList from './components/InventoryList';
import POSMode from './components/ScannerMode';
import Settings from './components/Settings';
import TransactionsPage from './components/TransactionsPage';

import CreditPage from './components/CreditPage';
import UserManagement from './components/UserManagement';
import LoginPage from './components/LoginPage';
import { RefreshProvider } from './src/context/RefreshContext';
import { AuthProvider, useAuth } from './src/context/AuthContext';

const AppContent: React.FC = () => {
  const { isAuthenticated, isAdmin, isLoading } = useAuth();
  const [currentView, setCurrentView] = useState<ViewState>(ViewState.POS);
  const [theme, setTheme] = useState<'dark' | 'light'>('light');
  const [isSidebarCollapsed, setIsSidebarCollapsed] = useState(true);

  useEffect(() => {
    // Apply theme to HTML element
    if (theme === 'dark') {
      document.documentElement.classList.add('dark');
    } else {
      document.documentElement.classList.remove('dark');
    }
  }, [theme]);

  const toggleTheme = () => {
    setTheme(prev => prev === 'dark' ? 'light' : 'dark');
  };

  // Show loading while checking auth
  if (isLoading) {
    return (
      <div className="flex h-screen items-center justify-center bg-gray-50 dark:bg-black">
        <div className="flex flex-col items-center gap-4">
          <div className="w-16 h-16 bg-black dark:bg-white rounded-2xl flex items-center justify-center animate-pulse">
            <span className="text-white dark:text-black font-black text-2xl">N</span>
          </div>
          <p className="text-gray-500 dark:text-zinc-400">Yükleniyor...</p>
        </div>
      </div>
    );
  }

  // Show login page if not authenticated
  if (!isAuthenticated) {
    return <LoginPage />;
  }

  const renderContent = () => {
    switch (currentView) {
      case ViewState.DASHBOARD:
        return <Dashboard />;
      case ViewState.INVENTORY:
        return <InventoryList />;
      case ViewState.POS:
        return <POSMode />;
      case ViewState.TRANSACTIONS:
        return <TransactionsPage />;

      case ViewState.CREDIT:
        return <CreditPage />;
      case ViewState.USERS:
        return <UserManagement />;
      case ViewState.SETTINGS:
        return <Settings />;
      default:
        return <Dashboard />;
    }
  };

  return (
    <div className="flex h-screen bg-gray-100 dark:bg-black text-gray-900 dark:text-white overflow-hidden font-sans select-none transition-colors duration-300">
      <Sidebar
        currentView={currentView}
        setView={setCurrentView}
        theme={theme}
        toggleTheme={toggleTheme}
        collapsed={isSidebarCollapsed}
        setCollapsed={setIsSidebarCollapsed}
        isAdmin={isAdmin}
      />
      <main className="flex-1 overflow-hidden relative bg-gray-50 dark:bg-black transition-colors duration-300">
        <div className="relative h-full">
          {renderContent()}
        </div>
      </main>
    </div>
  );
};

const App: React.FC = () => {
  return (
    <AuthProvider>
      <RefreshProvider>
        <AppContent />
      </RefreshProvider>
    </AuthProvider>
  );
};

export default App;