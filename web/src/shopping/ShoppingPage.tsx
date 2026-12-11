import { ExtraPanels } from "../extensions/ExtraPanels";
import { MealPrepSection } from "../mealPrep/MealPrepSection";
import { Button } from "../ui/Button";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { PageHeader } from "../ui/PageHeader";
import { aisleOf } from "./aisleGroups";
import { AisleSheet } from "./AisleSheet";
import { ListOrderSwitch } from "./ListOrderSwitch";
import { entriesIn, NOTHING_IN_SECTION, SECTION_NAMES, SHOPPING_SECTIONS } from "./sections";
import { ShoppingList } from "./ShoppingList";
import { ClearShopping } from "./ClearShopping";
import { useShopping } from "./useShopping";

export function ShoppingPage() {
  const shown = useShopping();
  const { shopping, entries, section, aisles, aisleMoving } = shown;
  const listOf = (shownEntries: typeof entries) => (
    <ShoppingList label={SECTION_NAMES[section]} emptyText={NOTHING_IN_SECTION[section]} entries={shownEntries} members={shown.members} aisles={aisles} order={shown.order} actions={{ changeAisle: aisleMoving.startMoving, bought: shown.bought, takeOff: shown.takeOff }} />
  );
  const everydayEntries = entriesIn(entries, "everyday");
  const looseMealPrep = entriesIn(entries, "meal_prep").filter((entry) => !entry.meal_plan_id);
  const canOrderShownList = section === "everyday" ? everydayEntries.length > 0 : looseMealPrep.length > 0;
  const buyFromPlan = async (entryId: string) => {
    const entry = entries.find((candidate) => candidate.id === entryId);
    if (entry) await shown.bought(entry);
  };
  return (
    <>
      <PageHeader kicker="What to buy" title="Shopping" />
      <div role="tablist" aria-label="Which list" className="toolbar place-tabs">
        {SHOPPING_SECTIONS.map((option) => (
          <Button key={option} role="tab" isPill isStrong={option === section} aria-selected={option === section} onClick={() => shown.showSection(option)}>
            {SECTION_NAMES[option]} · {entriesIn(entries, option).length}
          </Button>
        ))}
        <span className="spacer" />
        <ClearShopping section={section} entries={entries} onCleared={shopping.reload} />
      </div>
      {shopping.value && canOrderShownList && <ListOrderSwitch order={shown.order} onChoose={shown.chooseOrder} />}
      {shopping.isLoading && <LoadingPlaceholder label="Loading the shopping list" rows={4} />}
      {shopping.value && section === "everyday" && listOf(everydayEntries)}
      {shopping.value && section === "meal_prep" && (
        <MealPrepSection otherMealPrepShopping={looseMealPrep.length > 0 ? listOf(looseMealPrep) : null} onBought={buyFromPlan} />
      )}
      {aisleMoving.movingEntry && (
        <AisleSheet entry={aisleMoving.movingEntry} aisles={aisles} currentAisle={aisleOf(aisleMoving.movingEntry, aisles)} onMove={aisleMoving.moveTo} onClose={aisleMoving.stopMoving} />
      )}
      <ExtraPanels path="/shopping" />
    </>
  );
}
