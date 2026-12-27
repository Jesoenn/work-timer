import { invoke } from "@tauri-apps/api/core";

const ERROR_CODES = [
  "validation",
  "not_found",
  "conflict",
  "db",
  "io",
  "corrupt_db",
] as const;

export type AppErrorCode = (typeof ERROR_CODES)[number];

export class AppError extends Error {
  readonly code: AppErrorCode;

  constructor(code: AppErrorCode, message: string) {
    super(message);
    this.name = "AppError";
    this.code = code;
  }
}

function isAppErrorCode(value: unknown): value is AppErrorCode {
  return ERROR_CODES.some((code) => code === value);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

export function toAppError(error: unknown): AppError {
  if (error instanceof AppError) {
    return error;
  }

  if (isRecord(error) && isAppErrorCode(error.code) && typeof error.message === "string") {
    return new AppError(error.code, error.message);
  }

  if (typeof error === "string") {
    try {
      const parsed: unknown = JSON.parse(error);
      return toAppError(parsed);
    } catch {
      return new AppError("db", error);
    }
  }

  return new AppError("db", "Wystąpił nieoczekiwany błąd.");
}

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toAppError(error);
  }
}
