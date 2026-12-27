import { useEffect, useState } from "react";
import {
  isAlwaysOnTop as readAlwaysOnTop,
  setAlwaysOnTop,
} from "@/api/window";

export function useAlwaysOnTop() {
  const [isAlwaysOnTop, setIsAlwaysOnTop] = useState(false);

  useEffect(() => {
    void readAlwaysOnTop().then(setIsAlwaysOnTop);
  }, []);

  async function toggleAlwaysOnTop() {
    const nextAlwaysOnTop = !isAlwaysOnTop;
    await setAlwaysOnTop(nextAlwaysOnTop);
    setIsAlwaysOnTop(nextAlwaysOnTop);
  }

  return { isAlwaysOnTop, toggleAlwaysOnTop };
}
