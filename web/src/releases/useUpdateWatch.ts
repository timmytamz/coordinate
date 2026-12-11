import { useEffect, useState } from "react";
import { releases } from "../api/releases";
import type { VersionSummary } from "../api/releases.types";
import { rememberFirstBuild } from "./seenBuild";
import { hasNewBuild } from "./updateWatch";

const CHECK_EVERY_MILLISECONDS = 5 * 60 * 1000;
const RELOAD_AFTER_MILLISECONDS = 4000;

export function useUpdateWatch(): VersionSummary | null {
  const [updatingTo, setUpdatingTo] = useState<VersionSummary | null>(null);
  useEffect(() => {
    let isActive = true;
    let startedWith: string | null = null;
    let reloadTimer: number | undefined;
    const check = async () => {
      const latest = await releases.version().catch(() => null);
      if (!isActive || !latest || reloadTimer !== undefined) return;
      if (startedWith === null) {
        startedWith = latest.build;
        rememberFirstBuild(latest.build);
      } else if (hasNewBuild(startedWith, latest.build)) {
        setUpdatingTo(latest);
        reloadTimer = window.setTimeout(() => window.location.reload(), RELOAD_AFTER_MILLISECONDS);
      }
    };
    const checkWhenVisible = () => document.visibilityState === "visible" && void check();
    void check();
    const checking = window.setInterval(() => void check(), CHECK_EVERY_MILLISECONDS);
    document.addEventListener("visibilitychange", checkWhenVisible);
    return () => {
      isActive = false;
      window.clearInterval(checking);
      if (reloadTimer !== undefined) window.clearTimeout(reloadTimer);
      document.removeEventListener("visibilitychange", checkWhenVisible);
    };
  }, []);
  return updatingTo;
}
