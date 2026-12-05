import { useCallback, useEffect, useState } from "react";
import { bannerSupport, thisBrowser } from "./bannerSupport";
import type { DeviceBanners, DeviceBannerState } from "./bannerSupport.types";
import { bannersAreOnHere, turnOffBanners, turnOnBanners } from "./browserBanners";

const TURNED_OFF_HERE_KEY = "coordinate.banners-turned-off-here";

export function useDeviceBanners(): DeviceBanners {
  const [state, setState] = useState<DeviceBannerState>(() => {
    const support = bannerSupport(thisBrowser());
    return support === "ready" ? "checking" : support;
  });
  useEffect(() => {
    if (bannerSupport(thisBrowser()) !== "ready") return;
    bannersAreOnHere(localStorage.getItem(TURNED_OFF_HERE_KEY) === "yes")
      .then((isOn) => setState(isOn ? "on" : "off"))
      .catch(() => setState("off"));
  }, []);
  const turnOn = useCallback(async () => {
    setState("asking");
    try {
      const isOn = await turnOnBanners();
      if (isOn) localStorage.removeItem(TURNED_OFF_HERE_KEY);
      setState(isOn ? "on" : bannerSupport(thisBrowser()) === "blocked" ? "blocked" : "off");
    } catch {
      setState("failed");
    }
  }, []);
  const turnOff = useCallback(async () => {
    await turnOffBanners();
    localStorage.setItem(TURNED_OFF_HERE_KEY, "yes");
    setState("off");
  }, []);
  return { state, turnOn, turnOff };
}
