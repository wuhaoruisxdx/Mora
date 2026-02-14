/**
 * Thin wrapper around Tauri's `invoke` that catches errors gracefully.
 * Used by all stores so they can call backend commands without crashing
 * when the Rust backend is not yet available or returns an error.
 */
export async function tauriInvoke<T>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T | null> {
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke<T>(cmd, args);
  } catch (e) {
    console.error(`Tauri command "${cmd}" failed:`, e);
    return null;
  }
}
