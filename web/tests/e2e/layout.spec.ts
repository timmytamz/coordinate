import { expect, joinWithCode, personInNewBrowser, test } from "./household-fixture";
import {
  LAPTOP, PHONE, PLACES, SCREENS, buttonsWithWordsOutOfPlace, gapsBetweenParts, headerPictureDroppedBelowTitle, innerSpacingOfBoxes,
  notesWithoutABox, openOnScreen, rowEndsDroppedBelowTheirText, differentTabWidths, setUpABusyHome, thingsCutOffOrOffScreen,
} from "./layout-steps";

for (const screen of SCREENS) {
  test(`on a ${screen.name} nothing on any page is cut off or pushes the page sideways`, async ({ page, household }) => {
    await setUpABusyHome(page, household.address);
    const problemsByPage: Record<string, string[]> = {};

    for (const place of PLACES) {
      await openOnScreen(page, place.path, screen);
      problemsByPage[place.name] = await thingsCutOffOrOffScreen(page);
    }

    expect(problemsByPage).toEqual(Object.fromEntries(PLACES.map((place) => [place.name, []])));
  });

  test(`on a ${screen.name} every button keeps its words on one line, centred, in the app's font`, async ({ page, household }) => {
    await setUpABusyHome(page, household.address);
    const problemsByPage: Record<string, string[]> = {};

    for (const place of PLACES) {
      await openOnScreen(page, place.path, screen);
      problemsByPage[place.name] = await buttonsWithWordsOutOfPlace(page);
    }

    expect(problemsByPage).toEqual(Object.fromEntries(PLACES.map((place) => [place.name, []])));
  });
}

test("every note on People & agents sits in its own soft box", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);

  await openOnScreen(page, "/people", PHONE);

  expect(await notesWithoutABox(page)).toEqual([]);
});

test("the Invite someone steps are evenly spaced", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);

  await openOnScreen(page, "/people", PHONE);
  const gaps = await gapsBetweenParts(page, "Invite someone");

  expect(new Set(gaps).size).toBe(1);
});

test("on a computer the Invite someone button is only as wide as its words", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);

  await openOnScreen(page, "/people", LAPTOP);
  const button = await page.getByRole("button", { name: "Invite someone" }).boundingBox();

  expect(button?.width).toBeLessThan(240);
});

test("on a phone each change in What changed keeps its time and Undo beside it", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);

  await openOnScreen(page, "/", PHONE);

  expect(await rowEndsDroppedBelowTheirText(page, "What changed")).toEqual([]);
});

test("on a phone the chore day cards have the same inner spacing as the other boxes", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);

  await openOnScreen(page, "/chores", PHONE);
  const panelSpacing = await innerSpacingOfBoxes(page, "panel");
  const dayCardSpacing = await innerSpacingOfBoxes(page, "day-card");

  expect(new Set([...panelSpacing, ...dayCardSpacing]).size).toBe(1);
});

test("on a phone the inventory places line up as even buttons, none left alone on a row", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);

  await openOnScreen(page, "/fridge", PHONE);

  expect(await differentTabWidths(page, "Where it lives")).toBe(1);
});

test("on a tablet the page sits beside the menu, not underneath it", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);

  await openOnScreen(page, "/", SCREENS[2]);
  const menu = await page.getByRole("navigation", { name: "Main" }).boundingBox();
  const content = await page.getByRole("main").boundingBox();

  expect(content?.y).toBe(menu?.y);
});

test("on a tablet the header picture hides rather than dropping under a two-person greeting", async ({ page, browser, household }) => {
  const joinCode = await setUpABusyHome(page, household.address);
  await joinWithCode(await personInNewBrowser(browser, household.address, "Sam"), joinCode, "Our place");

  await openOnScreen(page, "/", SCREENS[2]);

  expect(await headerPictureDroppedBelowTitle(page)).toBe(false);
});

test("the chores page names the week in words", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);

  await openOnScreen(page, "/chores", LAPTOP);

  await expect(page.getByRole("main").getByText(/^Week of \d{1,2} [A-Z][a-z]+$/)).toBeVisible();
});
