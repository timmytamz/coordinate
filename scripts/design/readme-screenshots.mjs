import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { chromium } from "../../web/node_modules/playwright/index.mjs";
import { fillTheHomes } from "./readme-demo-home.mjs";

const PORT = 47_900;
const ADDRESS = `http://localhost:${PORT}`;
const ROOT = path.resolve(import.meta.dirname, "../..");
const OUTPUT = path.join(ROOT, "docs/screenshots");
const DESKTOP = { viewport: { width: 1280, height: 860 }, deviceScaleFactor: 2 };
const PHONE = { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true };

async function waitUntilAnswering() {
  for (let attempt = 0; attempt < 100; attempt += 1) {
    if (await fetch(`${ADDRESS}/api/status`).then((reply) => reply.ok).catch(() => false)) return;
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error("Coordinate never answered");
}

async function capture(browser, signedIn, shot, device) {
  const state = await signedIn.context.storageState();
  const context = await browser.newContext({ ...device, baseURL: ADDRESS, storageState: state, reducedMotion: "reduce" });
  const page = await context.newPage();
  await page.addInitScript((householdId) => {
    localStorage.setItem("coordinate.household", householdId);
    localStorage.setItem("coordinate.banner-invite-dismissed", "yes");
  }, shot.isAgentic ? signedIn.agenticHouseholdId : signedIn.householdId);
  await page.goto(shot.place);
  await page.waitForLoadState("networkidle");
  if (shot.thenOpen) {
    await shot.thenOpen(page).click();
    await page.waitForLoadState("networkidle");
  }
  await page.waitForTimeout(400);
  await page.screenshot({ path: path.join(OUTPUT, `${shot.name}.png`), fullPage: shot.isFullPage ?? false });
  await context.close();
}

const openTrip = (page) => page.getByText("Blue Mountains weekend").first();
const openCabinThread = (page) => page.getByRole("button", { name: "Open thread" }).nth(1);

const DESKTOP_SHOTS = [
  { name: "home", place: "/" },
  { name: "chores", place: "/chores" },
  { name: "fridge", place: "/fridge" },
  { name: "shopping", place: "/shopping" },
  { name: "meal-prep", place: "/shopping", thenOpen: (page) => page.getByText(/^Meal prep ·/).first() },
  { name: "trips", place: "/trips", thenOpen: openTrip },
  { name: "agents", place: "/people" },
  { name: "privacy", place: "/privacy" },
  { name: "messaging", place: "/messages", isAgentic: true, thenOpen: openCabinThread },
  { name: "agent-setup", place: "/messages", isAgentic: true },
  { name: "agent-replies", place: "/messages", isAgentic: true, thenOpen: (page) => page.getByRole("button", { name: "Start" }) },
];

const PHONE_SHOTS = [
  { name: "phone-today", place: "/" },
  { name: "phone-messaging", place: "/messages", isAgentic: true, thenOpen: openCabinThread },
  { name: "phone-trips", place: "/trips", thenOpen: openTrip },
];

async function captureSignUp(browser, device, name) {
  const context = await browser.newContext({ ...device, baseURL: ADDRESS });
  const page = await context.newPage();
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();
  await page.waitForLoadState("networkidle");
  await page.screenshot({ path: path.join(OUTPUT, `${name}.png`) });
  await context.close();
}

const dataFolder = fs.mkdtempSync(path.join(os.tmpdir(), "coordinate-readme-"));
const server = spawn(path.join(ROOT, "server/target/release/coordinate"), ["--port", String(PORT), "--data", dataFolder, "--no-open"], { stdio: "ignore" });
try {
  await waitUntilAnswering();
  fs.mkdirSync(OUTPUT, { recursive: true });
  const browser = await chromium.launch({ executablePath: "/opt/pw-browsers/chromium" });
  const signedIn = await fillTheHomes(browser, ADDRESS);
  await captureSignUp(browser, DESKTOP, "sign-up");
  for (const shot of DESKTOP_SHOTS) await capture(browser, signedIn, shot, DESKTOP);
  for (const shot of PHONE_SHOTS) await capture(browser, signedIn, shot, PHONE);
  await browser.close();
} finally {
  server.kill();
  fs.rmSync(dataFolder, { recursive: true, force: true });
}
