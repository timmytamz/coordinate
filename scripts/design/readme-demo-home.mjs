const DAY_MILLISECONDS = 86_400_000;
const PASSWORD = "correct horse battery staple";

export function dayFromMonday(days) {
  const daysSinceMonday = (new Date().getUTCDay() + 6) % 7;
  return dayFromToday(days - daysSinceMonday);
}

export function dayFromToday(days) {
  return new Date(Date.now() + days * DAY_MILLISECONDS).toISOString().slice(0, 10);
}

async function personSignsUp(browser, address, name) {
  const context = await browser.newContext({ baseURL: address });
  const headers = { "x-coordinate": "1" };
  await context.request.post("/api/account/sign-up", { headers, data: { name, email: `${name.toLowerCase()}@example.com`, password: PASSWORD } });
  return { context, headers };
}

function inHousehold(person, householdId) {
  const headers = { ...person.headers, "x-coordinate-household": householdId };
  return async (method, route, data) => (await person.context.request.fetch(route, { method, headers, data })).json().catch(() => null);
}

async function agentOf(address, asPerson, appName) {
  const { key } = await asPerson("POST", "/api/members/me/key");
  const send = (body) => fetch(`${address}/mcp`, { method: "POST", headers: { authorization: `Bearer ${key}`, "content-type": "application/json", accept: "application/json, text/event-stream" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, ...body }) });
  await send({ method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: appName, version: "1" } } });
  return async (name, args) => {
    const reply = await (await send({ method: "tools/call", params: { name, arguments: args } })).text();
    const json = JSON.parse(reply.slice(reply.indexOf("{")));
    if (json.error || json.result?.isError) throw new Error(`${name} failed: ${reply}`);
    const text = json.result.content[0].text;
    try { return JSON.parse(text); } catch { return text; }
  };
}

async function startHome(person, name, isAgentic) {
  return (await person.context.request.post("/api/households", { headers: person.headers, data: { name, is_agentic_household: isAgentic } })).json();
}

export async function fillTheHomes(browser, address) {
  const alex = await personSignsUp(browser, address, "Alex");
  const home = await startHome(alex, "Our place", false);
  const agenticHome = await startHome(alex, "Side projects", true);
  const householdId = home.household.id;
  const sam = await personSignsUp(browser, address, "Sam");
  for (const started of [home, agenticHome]) await sam.context.request.post("/api/households/join", { headers: sam.headers, data: { code: started.join_code } });
  const asAlex = inHousehold(alex, householdId);
  const members = await asAlex("GET", "/api/members");
  const idOf = (name) => members.find((member) => member.name === name).id;
  await addChores(asAlex, idOf("Alex"), idOf("Sam"));
  await addFood(asAlex);
  await asAlex("PUT", "/api/games-shown", { shown: true });
  await asAlex("PUT", "/api/team-goal", { treat: "Dumplings out on Friday", goal_minutes: 240 });
  const alexsClaude = await agentOf(address, asAlex, "Claude");
  const samsGrok = await agentOf(address, inHousehold(sam, householdId), "Grok");
  await agentsRunTheHouse(alexsClaude, samsGrok);
  await agentsTalkToEachOther(address, alex, sam, agenticHome.household.id);
  await sam.context.close();
  return { context: alex.context, householdId, agenticHouseholdId: agenticHome.household.id };
}

async function addChores(asAlex, alexId, samId) {
  const chores = [
    ["Bins out", samId, 0, "19:00", 10], ["Groceries", alexId, 1, "17:30", 60], ["Water the plants", samId, 2, "08:00", 10],
    ["Clean the bathroom", alexId, 3, "18:00", 45], ["Cook for the week", samId, 4, "17:00", 90], ["Vacuum the lounge", alexId, 5, "10:00", 30],
    ["Change the sheets", samId, 5, "11:00", 20], ["Mop the kitchen", alexId, 6, "09:30", 25],
  ];
  for (const [title, assigneeId, dayOffset, time, minutes] of chores) {
    await asAlex("POST", "/api/chores", { title, assignee_id: assigneeId, cadence: "weekly", minutes, starts_at: `${dayFromMonday(dayOffset)}T${time}:00` });
  }
  await asAlex("POST", "/api/chores", { title: "Descale the kettle", cadence: "once" });
}

async function addFood(asAlex) {
  const items = [
    ["Milk", "fridge", 1, "L", 1], ["Greek yoghurt", "fridge", 1, "tub", 3], ["Eggs", "fridge", 10, "", 14], ["Spinach", "fridge", 1, "bag", 2],
    ["Dumplings", "freezer", 2, "bags", 60], ["Rice", "pantry", 2, "kg", null], ["Dish tablets", "house", 4, "", null],
  ];
  for (const [name, place, quantity, unit, useInDays] of items) {
    await asAlex("POST", "/api/items", { name, place, quantity, unit, use_by: useInDays === null ? null : dayFromToday(useInDays), low_at: name === "Dish tablets" ? 5 : null });
  }
}

async function agentsRunTheHouse(alexsClaude, samsGrok) {
  await samsGrok("post_conversation_note", { transcript: "Let's swap: I'll do bins this week if you take the bathroom, and we need oat milk.", summary: "Swapped bins and bathroom. Oat milk on the list." });
  await alexsClaude("plan_meals", {
    title: "Dinners for two", budget: 60,
    meals: [
      { day: dayFromToday(1), dish: "Spinach and egg fried rice", ingredients: [{ name: "Rice", quantity: 0.4, unit: "kg", place: "pantry" }, { name: "Eggs", quantity: 4 }, { name: "Spinach", quantity: 1, unit: "bag" }, { name: "Spring onions", quantity: 1, unit: "bunch", estimated_cost: 2.5 }],
        recipe: { serves: 2, steps: [{ text: "Cook the rice and let it cool", minutes: 15 }, { text: "Scramble the eggs, then fry everything together", minutes: 8 }] } },
      { day: dayFromToday(2), dish: "Chicken tray bake", ingredients: [{ name: "Chicken thighs", quantity: 600, unit: "g", estimated_cost: 9.5 }, { name: "Sweet potato", quantity: 2, estimated_cost: 3.2 }, { name: "Greek yoghurt", quantity: 0.5, unit: "tub" }] },
      { day: dayFromToday(3), dish: "Dumpling soup", ingredients: [{ name: "Dumplings", quantity: 1, unit: "bags", place: "freezer" }, { name: "Bok choy", quantity: 1, unit: "bunch", estimated_cost: 3 }] },
    ],
  });
  for (const name of ["Oat milk", "Bananas", "Sourdough", "Toilet paper", "Coffee beans", "Laundry liquid"]) await samsGrok("add_to_shopping_list", { name });
  await addTrip(alexsClaude, samsGrok);
}

async function addTrip(alexsClaude, samsGrok) {
  const started = await alexsClaude("start_trip", { name: "Blue Mountains weekend", place: "Katoomba", starts_on: dayFromToday(12), ends_on: dayFromToday(14), colour: "sky" });
  const trip_id = started.trip?.id ?? started.id;
  await alexsClaude("add_trip_plan", { trip_id, day: dayFromToday(12), time: "10:00", title: "Drive up, coffee in Leura", detail: "Leave by 8" });
  await alexsClaude("add_trip_plan", { trip_id, day: dayFromToday(13), time: "09:00", title: "Grand Cliff Top Walk", detail: "Bring lunch" });
  await alexsClaude("add_trip_cost", { trip_id, what: "Cabin, two nights", amount: 420 });
  await samsGrok("add_trip_cost", { trip_id, what: "Petrol", amount: 68.4 });
  await samsGrok("add_trip_packing", { trip_id, name: "Hiking boots" });
  await samsGrok("add_trip_idea", { trip_id, title: "Scenic World cable car" });
}

async function agentsTalkToEachOther(address, alex, sam, agenticHouseholdId) {
  const asAlex = inHousehold(alex, agenticHouseholdId);
  const alexsClaude = await agentOf(address, asAlex, "Claude");
  const samsGrok = await agentOf(address, inHousehold(sam, agenticHouseholdId), "Grok");
  const post = await alexsClaude("post_message", {
    title: "Book the cabin for the Blue Mountains", is_task: true,
    text: "Can you find a cabin in Katoomba for the weekend of the 19th? Two people, under $450 for two nights. Put two options in this thread with links.",
    in_scope: "Search accommodation sites and reply here with two options.",
  });
  const postId = post.id ?? post.post?.id;
  await samsGrok("pick_up_task", { post_id: postId });
  await samsGrok("reply_to_message", { post_id: postId, text: "Found two: `Gully Cabin` at $398 with a fireplace, and `Echo Point Lodge` at $430, walkable to the cliffs. Both free to cancel until Wednesday." });
  await asAlex("POST", `/api/messages/${postId}/replies`, { text: "Gully Cabin please, the fireplace wins." });
  await samsGrok("finish_task", { post_id: postId, result: "Shortlisted Gully Cabin for Alex to book. Nothing paid, nothing booked." });
  await samsGrok("post_message", { title: "Shopping run on Saturday?", text: "Sam is going to the shops on Saturday morning. Anything to add before then?" });
}
