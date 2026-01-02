/**
 * Tauri IPC Service Wrapper
 * Provides platform detection and fallback for web development
 */

// Check if running in Tauri
export const isTauri = (): boolean => {
    const hasTauri = typeof window !== 'undefined' && '__TAURI__' in window;
    // Debug: Check what's available
    if (typeof window !== 'undefined' && !(window as any).__TAURI__DEBUG_LOGGED) {
        console.log('[tauriService] Checking Tauri environment:', {
            hasWindow: typeof window !== 'undefined',
            hasTauriProp: '__TAURI__' in window,
            tauriValue: (window as any).__TAURI__,
            tauriInternals: (window as any).__TAURI_INTERNALS__
        });
        (window as any).__TAURI__DEBUG_LOGGED = true;
    }
    return hasTauri;
};

// Dynamic import of Tauri API
let invoke: any = null;

const initTauri = async () => {
    if (isTauri() && !invoke) {
        const tauri = await import('@tauri-apps/api/core');
        invoke = tauri.invoke;
    }
};

// Initialize on load
if (typeof window !== 'undefined') {
    initTauri();
}

/**
 * Invoke a Tauri command with fallback for web
 */
export const tauriInvoke = async <T>(command: string, args?: Record<string, unknown>): Promise<T> => {
    if (!isTauri()) {
        throw new Error(`Tauri not available. Command: ${command}`);
    }

    await initTauri();

    if (!invoke) {
        throw new Error('Failed to initialize Tauri invoke');
    }

    return invoke(command, args);
};

/**
 * Open native file save dialog
 */
export const saveFileDialog = async (defaultPath?: string): Promise<string | null> => {
    if (!isTauri()) {
        return null;
    }

    const { save } = await import('@tauri-apps/plugin-dialog');
    return save({
        defaultPath,
        filters: [{ name: 'CSV', extensions: ['csv'] }]
    });
};
