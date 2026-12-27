import { invokeCommand } from "@/api/error";

export type Company = {
  id: number;
  name: string;
  createdAtMs: number;
};

export type CompanyListItem = Company & {
  monthDurationSeconds: number;
  lastEntryAtMs: number | null;
};

export async function getCompanies(): Promise<CompanyListItem[]> {
  return invokeCommand<CompanyListItem[]>("get_companies");
}

export async function createCompany(name: string): Promise<Company> {
  return invokeCommand<Company>("create_company", { name });
}

export async function renameCompany(id: number, name: string): Promise<Company> {
  return invokeCommand<Company>("rename_company", { id, name });
}

export async function deleteCompany(id: number): Promise<void> {
  await invokeCommand("delete_company", { id });
}
