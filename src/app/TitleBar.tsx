import { Maximize2, Minimize2, Pin } from "lucide-react";
import { useAlwaysOnTop } from "@/features/window/useAlwaysOnTop";
import { useCompactToggle } from "@/features/window/useCompactToggle";
import { useWindowChrome } from "@/features/window/useWindowChrome";
import { cn } from "@/lib/utils";

const captionButtonClass =
  "inline-flex h-8 w-[46px] shrink-0 items-center justify-center text-foreground outline-none hover:bg-muted";

export function TitleBar() {
  const { isAlwaysOnTop, toggleAlwaysOnTop } = useAlwaysOnTop();
  const { isCompact, toggleCompact } = useCompactToggle();
  const { minimize, close } = useWindowChrome();

  return (
    <header
      data-tauri-drag-region
      className="flex h-8 shrink-0 items-stretch justify-between border-b border-border"
    >
      <span
        data-tauri-drag-region
        className="flex items-center px-3 text-sm"
      >
        Pracomierz
      </span>
      <div
        className="flex items-stretch"
        onMouseDown={(event) => {
          event.preventDefault();
        }}
      >
        <button
          type="button"
          className={captionButtonClass}
          aria-label="Zawsze na wierzchu"
          aria-pressed={isAlwaysOnTop}
          onClick={() => {
            void toggleAlwaysOnTop();
          }}
        >
          <Pin
            className={cn("size-3.5", isAlwaysOnTop && "fill-current")}
            strokeWidth={1.25}
          />
        </button>
        <button
          type="button"
          className={captionButtonClass}
          aria-label="Minimalizuj"
          onClick={() => {
            void minimize();
          }}
        >
          <svg
            viewBox="0 0 10 10"
            className="size-2.5"
            aria-hidden="true"
          >
            <path d="M0 5h10" stroke="currentColor" strokeWidth="1" />
          </svg>
        </button>
        <button
          type="button"
          className={captionButtonClass}
          aria-label={isCompact ? "Pełny widok" : "Widok kompaktowy"}
          aria-pressed={isCompact}
          onClick={toggleCompact}
        >
          {isCompact ? (
            <Maximize2 className="size-3.5" strokeWidth={1.25} />
          ) : (
            <Minimize2 className="size-3.5" strokeWidth={1.25} />
          )}
        </button>
        <button
          type="button"
          className="inline-flex h-8 w-[46px] shrink-0 items-center justify-center text-foreground outline-none hover:bg-destructive hover:text-primary-foreground"
          aria-label="Zamknij"
          onClick={() => {
            void close();
          }}
        >
          <svg
            viewBox="0 0 10 10"
            className="size-2.5"
            aria-hidden="true"
          >
            <path
              d="M1 1l8 8M9 1L1 9"
              stroke="currentColor"
              strokeWidth="1"
            />
          </svg>
        </button>
      </div>
    </header>
  );
}
