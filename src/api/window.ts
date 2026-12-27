import { getCurrentWindow } from "@tauri-apps/api/window";

export async function minimizeWindow(): Promise<void> {
  await getCurrentWindow().minimize();
}

export async function closeWindow(): Promise<void> {
  await getCurrentWindow().close();
}

export async function setAlwaysOnTop(alwaysOnTop: boolean): Promise<void> {
  await getCurrentWindow().setAlwaysOnTop(alwaysOnTop);
}

export async function isAlwaysOnTop(): Promise<boolean> {
  return getCurrentWindow().isAlwaysOnTop();
}
