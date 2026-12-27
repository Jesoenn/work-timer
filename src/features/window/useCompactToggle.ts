import { useState } from "react";

export function useCompactToggle() {
  const [isCompact, setIsCompact] = useState(false);

  function toggleCompact() {
    setIsCompact((current) => !current);
  }

  return { isCompact, toggleCompact };
}
