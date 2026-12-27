import { Outlet } from "react-router";
import { AppNav } from "@/app/AppNav";
import { TitleBar } from "@/app/TitleBar";

export function AppLayout() {
  return (
    <div className="flex h-full flex-col bg-background text-foreground">
      <TitleBar />
      <AppNav />
      <main className="min-h-0 flex-1 overflow-hidden p-4">
        <Outlet />
      </main>
    </div>
  );
}
