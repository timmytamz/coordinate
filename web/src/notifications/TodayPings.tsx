import { household } from "../api/household";
import { notificationsApi, pingsApi } from "../api/notifications";
import { useResource } from "../api/useResource";
import { PingsForYou } from "./PingsForYou";
import { TurnOnInvite } from "./TurnOnInvite";
import { useDeviceBanners } from "./useDeviceBanners";

export function TodayPings() {
  const pings = useResource(pingsApi.list);
  const me = useResource(household.me);
  const reach = useResource(notificationsApi.people);
  const banners = useDeviceBanners();
  const pingsForYou = pings.value?.for_you ?? [];
  if (pings.isLoading || me.isLoading || reach.isLoading) return null;
  if (pingsForYou.length > 0) return <PingsForYou pings={pingsForYou} onChange={pings.reload} />;
  const getsBanners = reach.value?.some((person) => person.member_id === me.value?.id && person.gets_banners) ?? false;
  return <TurnOnInvite banners={banners} getsBanners={getsBanners} />;
}
