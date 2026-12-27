import { NavLink } from "react-router";
import { cn } from "@/lib/utils";

const navItems = [
  { to: "/", label: "Zegar" },
  { to: "/history", label: "Historia" },
  { to: "/companies", label: "Klienci" },
] as const;

export function AppNav() {
  return (
    <nav className="flex shrink-0 justify-end px-3 py-2">
      <div className="flex gap-0.5 rounded-md bg-muted p-0.5">
        {navItems.map((item) => (
          <NavLink
            key={item.to}
            to={item.to}
            end={item.to === "/"}
            className={({ isActive }) =>
              cn(
                "rounded-sm px-2.5 py-1 text-sm text-muted-foreground outline-none transition-colors hover:bg-background hover:text-foreground active:bg-card active:text-foreground focus-visible:ring-2 focus-visible:ring-ring/50",
                isActive &&
                  "bg-card text-foreground hover:bg-card active:bg-card",
              )
            }
          >
            {item.label}
          </NavLink>
        ))}
      </div>
    </nav>
  );
}
