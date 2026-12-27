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
                "rounded-sm px-2.5 py-1 text-sm text-muted-foreground hover:bg-background/60 hover:text-foreground",
                isActive && "bg-background font-medium text-foreground hover:bg-background",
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
