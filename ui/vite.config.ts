import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// The JUnit XML of the tests goes next to the one of `cargo nextest`, so that one glob finds both.
const junit = "../target/vitest/ui/junit.xml";

export default defineConfig({
  plugins: [react()],
  // The window loads the files from the shell; no dev server is involved in the build.
  base: "./",
  build: { outDir: "dist", emptyOutDir: true },
  test: {
    environment: "node",
    // The first type-aware lint of the boundary tests takes seconds on a slow runner.
    testTimeout: 60_000,
    include: ["src/**/*.test.ts"],
    reporters: ["default", "junit"],
    outputFile: { junit },
  },
});
