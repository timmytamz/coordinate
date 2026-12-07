import { expect, test } from "./household-fixture";
import { LAPTOP, PHONE, PLACES, openOnScreen, setUpABusyHome } from "./layout-steps";
import { CLAY_GROUND, boxesDrawnWithAThinOutline, pageGroundColour, raisedBoxesWithoutAShadow, typingBoxesNotPressedIn } from "./soft-clay-steps";

const everyPageClean = () => Object.fromEntries(PLACES.map((place) => [place.name, []]));

test("every page sits on warm clay instead of plain white", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);
  const groundByPage: Record<string, string> = {};

  for (const place of PLACES) {
    await openOnScreen(page, place.path, LAPTOP);
    groundByPage[place.name] = await pageGroundColour(page);
  }

  expect(groundByPage).toEqual(Object.fromEntries(PLACES.map((place) => [place.name, CLAY_GROUND])));
});

for (const screen of [PHONE, LAPTOP]) {
  test(`on a ${screen.name} every tile, panel, row and button stands up off the page with a soft shadow`, async ({ page, household }) => {
    await setUpABusyHome(page, household.address);
    const flatBoxesByPage: Record<string, string[]> = {};

    for (const place of PLACES) {
      await openOnScreen(page, place.path, screen);
      flatBoxesByPage[place.name] = await raisedBoxesWithoutAShadow(page);
    }

    expect(flatBoxesByPage).toEqual(everyPageClean());
  });

  test(`on a ${screen.name} no box is drawn with a thin outline any more`, async ({ page, household }) => {
    await setUpABusyHome(page, household.address);
    const outlinedBoxesByPage: Record<string, string[]> = {};

    for (const place of PLACES) {
      await openOnScreen(page, place.path, screen);
      outlinedBoxesByPage[place.name] = await boxesDrawnWithAThinOutline(page);
    }

    expect(outlinedBoxesByPage).toEqual(everyPageClean());
  });
}

test("boxes you type into look pressed into the clay", async ({ page, household }) => {
  await setUpABusyHome(page, household.address);
  const raisedFieldsByPage: Record<string, string[]> = {};

  for (const place of PLACES) {
    await openOnScreen(page, place.path, LAPTOP);
    raisedFieldsByPage[place.name] = await typingBoxesNotPressedIn(page);
  }

  expect(raisedFieldsByPage).toEqual(everyPageClean());
});
