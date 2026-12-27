import { invokeCommand } from "@/api/error";

export type Settings = {
  alwaysOnTop: boolean;
  compact: boolean;
  lastCompanyId: number | null;
  windowX: number | null;
  windowY: number | null;
};

export async function getSettings(): Promise<Settings> {
  return invokeCommand<Settings>("get_settings");
}

export async function updateSettings(settings: Settings): Promise<Settings> {
  return invokeCommand<Settings>("update_settings", { settings });
}
