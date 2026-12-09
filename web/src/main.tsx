import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { rememberInviteFromAddress } from "./households/invite/pendingInvite";
import { registerServiceWorker } from "./notifications/browserBanners";
import { listenForInstallPrompt } from "./onboarding/installPrompt";
import "@fontsource/instrument-serif/latin-400.css";
import "@fontsource/dm-sans/latin-400.css";
import "@fontsource/dm-sans/latin-600.css";
import "@fontsource/dm-mono/latin-400.css";
import "./theme/tokens.css";
import "./theme/components.css";
import "./theme/navigation.css";
import "./theme/phone.css";
import "./theme/narrow.css";
import "./theme/wide.css";
import "./theme/notifications.css";
import "./theme/loading.css";
import "./theme/avatars.css";
import "./theme/motion.css";
import "./theme/games.css";
import "./theme/quickAdd.css";
import "./theme/shopping.css";
import "./theme/mealPrep.css";
import "./theme/saving.css";
import "./theme/privacy.css";
import "./theme/talk.css";
import "./theme/ideasBoard.css";
import "./theme/search.css";
import "./theme/trips.css";
import "./theme/releases.css";
import "./theme/agenticMessaging.css";
import "./theme/agentSeats.css";
import "./theme/chatBubbles.css";
import "./theme/agenticSetup.css";
import "./theme/help.css";
import "./theme/asks.css";

rememberInviteFromAddress();
registerServiceWorker();
listenForInstallPrompt();

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
