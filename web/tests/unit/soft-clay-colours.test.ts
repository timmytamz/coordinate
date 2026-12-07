import fs from "node:fs";
import path from "node:path";

const WEB_FOLDER = path.resolve(import.meta.dirname, "../..");
const readWebFile = (file: string) => fs.readFileSync(path.join(WEB_FOLDER, file), "utf8");
const TOKENS = readWebFile("src/theme/tokens.css");
const OPENING_PAGE = readWebFile("index.html");
const INSTALLED_APP = JSON.parse(readWebFile("public/manifest.webmanifest"));
const READABLE_TEXT = 4.5;

function token(name: string): string {
  const found = TOKENS.match(new RegExp(`--${name}:\\s*(#[0-9a-f]{6})`, "i"));
  if (!found) throw new Error(`tokens.css has no --${name} colour`);
  return found[1];
}

function brightness(hex: string): number {
  const [red, green, blue] = [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16) / 255)
    .map((channel) => (channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4));
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

function contrast(text: string, behind: string): number {
  const [lighter, darker] = [brightness(text), brightness(behind)].sort((first, second) => second - first);
  return (lighter + 0.05) / (darker + 0.05);
}

describe("the soft clay colours", () => {
  it("make the page a warm clay colour, not plain white", () => {
    expect(token("page")).toBe("#f4efe7");
  });

  it("make raised boxes a lighter clay than the page so they stand out", () => {
    expect(brightness(token("raised"))).toBeGreaterThan(brightness(token("page")));
  });

  it.each([["page"], ["raised"], ["sidebar"], ["stone"]])("keep grey helper text readable on the %s colour", (surface) => {
    expect(contrast(token("muted"), token(surface))).toBeGreaterThanOrEqual(READABLE_TEXT);
  });

  it.each([["salmon"], ["butter"], ["pink"], ["sky"], ["mint"], ["lilac"]])("keep dark text readable on %s tiles", (tone) => {
    expect(contrast(token("ink"), token(tone))).toBeGreaterThanOrEqual(READABLE_TEXT);
  });

  it.each([["shadow-raised"], ["shadow-tile"], ["shadow-pressed"], ["shadow-button"]])("define the %s depth once for every screen to share", (shadow) => {
    expect(TOKENS).toMatch(new RegExp(`--${shadow}:`));
  });

  it("show the clay colour behind the phone's top bar, not white", () => {
    expect(OPENING_PAGE).toContain(`<meta name="theme-color" content="${token("page")}" />`);
  });

  it("paint the clay colour while the app is still opening, so it never flashes white", () => {
    expect(OPENING_PAGE).toMatch(new RegExp(`body \\{[^}]*background: ${token("page")}`));
  });

  it("give the installed app a clay splash screen and top bar", () => {
    expect([INSTALLED_APP.background_color, INSTALLED_APP.theme_color]).toEqual([token("page"), token("page")]);
  });
});
