// Einzige Stelle, an der die Oberfläche mit dem Rust-Kern spricht.
// Alle Aufrufe laufen über diese Datei, damit sie in Tests ersetzbar bleiben.
import { invoke } from "@tauri-apps/api/core";

export interface AppInfo {
  name: string;
  version: string;
}

export function ladeAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}
