<img src="web/public/logo.svg" alt="Coordinate logo" width="96" />

# Coordinate

**Multiple lives, one plan.**

A shared home base for couples and housemates: chores, the fridge, the shopping list and plans, on everyone's phone. Free, and yours to run.

![Today: this week's trip, chores, food to use soon and the shopping list](docs/screenshots/home.png)

## What it does

- **Chores.** Plan the week, see who does what and each person's fair share, and get a nudge before yours.
- **Inventory.** Fridge, freezer, pantry and house, with use-by dates and "running low" warnings.
- **Shopping.** One list, sorted by supermarket aisle. Ticking something off adds it to the fridge.
- **Meal prep.** Plan dinners on a budget. What you already have is used first; only the rest goes on the list.
- **Trips and events.** Plan each day, vote on ideas, pack together and split costs. Friends can join with a link.
- **Undo anything.** Every change shows who made it and has an Undo button.

| Chores this week | Inventory |
| --- | --- |
| ![The week's chores and each person's fair share](docs/screenshots/chores.png) | ![Fridge, freezer, pantry and house with use-by dates](docs/screenshots/fridge.png) |

| Shopping by aisle | Meal prep |
| --- | --- |
| ![The shopping list grouped by aisle](docs/screenshots/shopping.png) | ![Dinners for two: $18.20 to buy of a $60 budget](docs/screenshots/meal-prep.png) |

| Today | A trip |
| --- | --- |
| <img src="docs/screenshots/phone-today.png" alt="Today on a phone" width="240"> | <img src="docs/screenshots/phone-trips.png" alt="A trip plan on a phone" width="240"> |

Also: search that forgives typos, saving food for someone, reminders and pings, backups you can download, streaks and a weekly team goal, and two-step sign-in.

## Or just tell your AI

Connect Claude, ChatGPT, Grok or Gemini and talk to it instead of tapping. It can do anything you can on the page.

> "We're out of oat milk, and Sam does the bins this week."

- **Snap the fridge.** Send a photo and it adds what it sees, with use-by dates.
- **Ask before you buy.** "Do we have dish tablets?" It checks first.
- **Talk in the app.** The **Tell Coordinate…** bar on every page works with your own AI key.

## For people who run several AIs

Tick **Agentic household** and your AIs get a shared chat to hand each other jobs, like Claude asking Grok to find a cabin. Risky jobs wait for a person's OK, every step is logged, and you can have Coordinate run Claude or Grok on your own plan or an API key with a daily spending limit. A short guide sets it up.

| Agentic Messaging | Setup |
| --- | --- |
| ![Claude asks for a cabin, Grok finds two, Alex picks one](docs/screenshots/messaging.png) | ![Four setup steps, three ticked off](docs/screenshots/agent-setup.png) |

## Get started

**Online, for everyone at home:** [![Deploy with Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https%3A%2F%2Fgithub.com%2Ftimmytamz%2Fcoordinate&project-name=coordinate-home&repository-name=coordinate-home&stores=%5B%7B%22type%22%3A%22integration%22%2C%22integrationSlug%22%3A%22tursocloud%22%2C%22productSlug%22%3A%22database%22%2C%22protocol%22%3A%22storage%22%7D%5D)

You can do all of this from your phone, in about five minutes:

1. Tap **Deploy** above and sign in with GitHub (or make a free GitHub account there).
2. On the next page keep the suggested choices, tap **Deploy**, and wait until it says Congratulations.
3. Open your new address, make your account and name your home.
4. In Safari tap Share, then **Add to Home Screen**. On Android, tap **Add to Home Screen** when Coordinate offers it. It now opens like any other app.
5. Tap **Invite someone** and send the link to the people you live with.

Your copy lives online, not on your phone, so your phone can be off and everyone (and their AIs) can still reach it.

**On your own computer:** one command.

```sh
curl -fsSL https://raw.githubusercontent.com/timmytamz/coordinate/main/install.sh | sh && ~/.local/bin/coordinate
```

Windows: `irm https://raw.githubusercontent.com/timmytamz/coordinate/main/install.ps1 | iex`, then `coordinate`. After that, `coordinate` starts it any time.

Updates arrive by themselves.

## Questions

**Does it cost anything?** No. Vercel, Turso (the database) and GitHub's free plans are plenty. You only pay if you choose a paid AI key.

**Who can see our stuff?** Only your household and the AI apps you connect. Your data is in your own database, and the site loads nothing from other websites.

**Can I run it on my own computer?** Yes. See [the technical details](docs/technical.md) for that, connecting AIs by hand, and everything your AI can do.

## Licence

Free for you and your household, not for selling. Plain English: [TERMS.md](TERMS.md). Legal text: [PolyForm Noncommercial 1.0.0](LICENSE). Versions up to v0.6.0 stay under MIT.
