import { invokeCommand } from "@/api/error";

export type Entry = {
  id: number;
  companyId: number | null;
  companyName: string;
  startedAtMs: number;
  stoppedAtMs: number;
  durationSeconds: number;
  note: string | null;
};

export async function getEntries(fromMs: number, toMs: number): Promise<Entry[]> {
  return invokeCommand<Entry[]>("get_entries", { fromMs, toMs });
}

export async function deleteEntry(id: number): Promise<void> {
  await invokeCommand("delete_entry", { id });
}
