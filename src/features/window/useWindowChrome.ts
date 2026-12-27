import { closeWindow, minimizeWindow } from "@/api/window";

export function useWindowChrome() {
  async function minimize() {
    await minimizeWindow();
  }

  async function close() {
    await closeWindow();
  }

  return { minimize, close };
}
