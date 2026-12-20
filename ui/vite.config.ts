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
    include: ["src/**/*.test.ts"],
    reporters: ["default", "junit"],
    outputFile: { junit },
  },
});
