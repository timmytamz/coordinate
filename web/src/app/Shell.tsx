import type { ComponentType } from "react";
import { ChoresPage } from "../chores/ChoresPage";
import { useExtensions } from "../extensions/extensionsContext";
import { ExtraFrame } from "../extensions/ExtraFrame";
import { FeedbackPage } from "../feedback/FeedbackPage";
import { FridgePage } from "../fridge/FridgePage";
import { ShoppingPage } from "../shopping/ShoppingPage";
import { TripsPage } from "../trips/TripsPage";
import { HelpPage } from "../help/HelpPage";
import { HomePage } from "../home/HomePage";
import { placeForPath } from "../navigation/places";
import { useCurrentPath } from "../navigation/useCurrentPath";
import { InboxBell } from "../notifications/InboxBell";
import { InboxPage } from "../notifications/InboxPage";
import { NotificationsPage } from "../notifications/NotificationsPage";
import { PeoplePage } from "../people/PeoplePage";
import { PrivacyPage } from "../privacy/PrivacyPage";
import { TeamFeedbackPage } from "../teamFeedback/TeamFeedbackPage";
import { IdeasBoardPage } from "../ideasBoard/IdeasBoardPage";
import { UpdatingBanner } from "../releases/UpdatingBanner";
import { WhatsNewPage } from "../releases/WhatsNewPage";
import { HouseholdSwitcher } from "../households/HouseholdSwitcher";
import { TalkPage } from "../talk/TalkPage";
import { TalkDock } from "../talk/TalkDock";
import { TalkProvider } from "../talk/TalkProvider";
import { AvatarBookProvider } from "../avatars/AvatarBookProvider";
import { QuickAddProvider } from "../quickAdd/QuickAddProvider";
import { QuickAddSheetWhenOpen } from "../quickAdd/QuickAddSheetWhenOpen";
import { FoundAnnouncer } from "../search/FoundAnnouncer";
import { SearchButton, SearchSheetWhenOpen } from "../search/SearchButtons";
import { SearchProvider } from "../search/SearchProvider";
import { SearchSheet } from "../search/SearchSheet";
import { AccountButton } from "./AccountButton";
import { HouseholdContext } from "./householdContext";
import type { ShellProps } from "./shell.types";
import { ProblemBanner } from "./ProblemBanner";
import { AskCards } from "../asks/AskCards";
import { AgenticBadge } from "../agenticMessaging/AgenticBadge";
import { MessagingPage } from "../agenticMessaging/MessagingPage";
import { Sidebar } from "./Sidebar";
import { TabBar } from "./TabBar";

const PAGES: Record<string, ComponentType> = {
  "/": HomePage,
  "/chores": ChoresPage,
  "/fridge": FridgePage,
  "/shopping": ShoppingPage,
  "/trips": TripsPage,
  "/people": PeoplePage,
  "/feedback": FeedbackPage,
  "/notifications": NotificationsPage,
  "/inbox": InboxPage,
  "/privacy": PrivacyPage,
  "/talk": TalkPage,
  "/team-feedback": TeamFeedbackPage,
  "/ideas": IdeasBoardPage,
  "/whats-new": WhatsNewPage,
  "/messages": MessagingPage,
  "/help": HelpPage,
};

export function Shell({ overview, current, onSwitch, onChooseAnother, onChanged, onSignOut }: ShellProps) {
  const { pages } = useExtensions();
  const place = placeForPath(useCurrentPath(), pages.map((extra) => extra.place));
  const CurrentPage = PAGES[place.path] ?? pages.find((extra) => extra.place.path === place.path)?.page ?? PAGES["/"];
  const accountButton = (className: string, showsName: boolean) => (
    <AccountButton className={className} showsName={showsName} onSwitch={onSwitch} onChooseAnother={onChooseAnother} />
  );
  return (
    <HouseholdContext.Provider value={{ overview, current, onChanged, onSignOut }}>
      <AvatarBookProvider reloadWhen={place.path}>
      <QuickAddProvider>
      <SearchProvider>
      <TalkProvider>
      <div className={current.is_agentic_household ? "shell shell-agentic" : "shell"}>
        <Sidebar currentPath={place.path} footer={accountButton("account-wide", true)} isAgenticHousehold={current.is_agentic_household}>
          <HouseholdSwitcher households={overview.households} current={current} onSwitch={onSwitch} onChooseAnother={onChooseAnother} />
        </Sidebar>
        <main className="page">
          <SearchButton />
          <InboxBell currentPath={place.path} />
          {accountButton("account-phone only-phone", false)}
          {current.is_agentic_household && <AgenticBadge householdName={current.name} />}
          <ProblemBanner />
          <UpdatingBanner />
          <AskCards />
          <CurrentPage />
        </main>
        <TalkDock currentPath={place.path} />
        <TabBar currentPath={place.path} />
        <QuickAddSheetWhenOpen currentPath={place.path} />
        <SearchSheetWhenOpen><SearchSheet /></SearchSheetWhenOpen>
        <FoundAnnouncer />
        <ExtraFrame />
      </div>
      </TalkProvider>
      </SearchProvider>
      </QuickAddProvider>
      </AvatarBookProvider>
    </HouseholdContext.Provider>
  );
}
