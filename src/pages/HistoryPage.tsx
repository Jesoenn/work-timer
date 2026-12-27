import { Button } from "@/components/ui/button";

const previewVariants = [
  { variant: "default", label: "Default" },
  { variant: "outline", label: "Outline" },
  { variant: "secondary", label: "Secondary" },
  { variant: "ghost", label: "Ghost" },
  { variant: "destructive", label: "Destructive" },
] as const;

const previewHoverClass = {
  default: "bg-primary/80",
  outline: "bg-muted",
  secondary: "bg-muted",
  ghost: "bg-muted",
  destructive: "bg-destructive/20",
} as const;

const previewActiveClass = {
  default: "bg-primary/70",
  outline: "bg-accent",
  secondary: "bg-accent",
  ghost: "bg-accent",
  destructive: "bg-destructive/30",
} as const;

export function HistoryPage() {
  return (
    <section>
      <h1 className="text-lg font-medium">Podgląd UI</h1>
      <p className="mt-2 text-sm text-muted-foreground">
        Tymczasowy podgląd przycisków. Zniknie przy wdrożeniu Historii.
      </p>
      <div className="mt-4 flex flex-col gap-3">
        {previewVariants.map((item) => (
          <div key={item.variant} className="flex flex-col gap-1.5">
            <p className="text-sm font-medium">{item.label}</p>
            <div className="flex flex-wrap gap-2">
              <Button variant={item.variant}>Domyślny</Button>
              <Button
                variant={item.variant}
                className={previewHoverClass[item.variant]}
              >
                Hover
              </Button>
              <Button
                variant={item.variant}
                className={previewActiveClass[item.variant]}
              >
                Active
              </Button>
              <Button variant={item.variant} disabled>
                Disabled
              </Button>
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}
