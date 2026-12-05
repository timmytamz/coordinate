import { budgetWords, dishFacts, foldAfter, nextMealToCook, splitSummary, timerText } from "../../src/mealPrep/mealPrepWords";
import { fromHome, mealPlan, plannedMeal, toBuy } from "./mealPlanBuilders";

describe("the one line under each dish", () => {
  it("counts what comes from home and what to buy", () => {
    const stirFry = plannedMeal("Stir-fry", [fromHome("Chicken"), fromHome("Spinach"), fromHome("Rice"), fromHome("Soy sauce"), toBuy("Ginger")]);

    expect(splitSummary(stirFry)).toBe("4 from home · 1 to buy");
  });

  it("says when everything is already at home", () => {
    expect(splitSummary(plannedMeal("Fried rice", [fromHome("Eggs"), fromHome("Rice")]))).toBe("All 2 from home");
  });

  it("says when everything needs buying", () => {
    expect(splitSummary(plannedMeal("Tacos", [toBuy("Mince"), toBuy("Tortillas")]))).toBe("2 to buy");
  });

  it("warns when saved food was used up elsewhere", () => {
    const missing = { ...fromHome("Chicken"), status: "missing_now" as const };

    expect(splitSummary(plannedMeal("Stir-fry", [missing, fromHome("Rice")]))).toBe("1 from home · 1 missing now");
  });

  it("says when a dish has no ingredients listed", () => {
    expect(splitSummary(plannedMeal("Leftovers", []))).toBe("No ingredients listed");
  });
});

describe("the budget words", () => {
  it("shows what's left of the budget", () => {
    expect(budgetWords(mealPlan())).toEqual({ spend: "$49.00", budget: "budget $120.00", standing: "$71.00 left", isOver: false });
  });

  it("says kindly how much it's over", () => {
    expect(budgetWords(mealPlan({ budget: 40, budget_left: -9 })).standing).toBe("About $9.00 over");
  });

  it("leaves the budget out when there isn't one", () => {
    expect(budgetWords(mealPlan({ budget: null, budget_left: null }))).toEqual({ spend: "$49.00", budget: null, standing: null, isOver: false });
  });

  it("says how many things still need a price", () => {
    expect(budgetWords(mealPlan({ unpriced_count: 2 })).standing).toBe("$71.00 left · 2 need a price");
  });
});

describe("long lists of ingredients", () => {
  it("shows the first four and counts the rest", () => {
    expect(foldAfter(["a", "b", "c", "d", "e", "f"], 4)).toEqual({ shown: ["a", "b", "c", "d"], hiddenCount: 2 });
  });

  it("hides nothing when the list is short", () => {
    expect(foldAfter(["a", "b"], 4)).toEqual({ shown: ["a", "b"], hiddenCount: 0 });
  });
});

describe("the dish facts", () => {
  it("lists serves, minutes and ingredient count", () => {
    const curry = plannedMeal("Butter chicken", [fromHome("Chicken"), toBuy("Cream")], { recipe: { serves: 4, total_minutes: 55, steps: [] } });

    expect(dishFacts(curry)).toEqual(["Serves 4", "55 min", "2 ingredients"]);
  });

  it("only counts ingredients when there's no recipe", () => {
    expect(dishFacts(plannedMeal("Toast", [fromHome("Bread")]))).toEqual(["1 ingredient"]);
  });
});

describe("which dish is next", () => {
  it("is the first one not cooked yet from today on", () => {
    const plan = mealPlan({ meals: [
      plannedMeal("Sunday roast", [], { id: "sun", day: "2026-12-06", cooked: false }),
      plannedMeal("Stir-fry", [], { id: "mon", day: "2026-12-07", cooked: true }),
      plannedMeal("Traybake", [], { id: "tue", day: "2026-12-08" }),
    ] });

    expect(nextMealToCook(plan, "2026-12-07")).toBe("tue");
  });
});

describe("the step timer", () => {
  it("shows minutes and seconds", () => {
    expect(timerText(8 * 60)).toBe("08:00");
    expect(timerText(65)).toBe("01:05");
    expect(timerText(0)).toBe("00:00");
  });
});
