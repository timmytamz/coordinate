import path from "node:path";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

const serverAddress = "http://localhost:7420";
const NO_EXTENSIONS = path.resolve(import.meta.dirname, "src/extensions/none.ts");

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      "coordinate-extensions": process.env.COORDINATE_EXTENSIONS ?? NO_EXTENSIONS,
      "@coordinate": path.resolve(import.meta.dirname, "src"),
    },
  },
  server: { proxy: { "/api": serverAddress, "/mcp": serverAddress, "/calendar": serverAddress } },
  test: {
    environment: "jsdom",
    globals: true,
    include: ["tests/unit/**/*.test.{ts,tsx}"],
    setupFiles: ["tests/unit/setup.ts"],
    pool: "threads",
  },
});
