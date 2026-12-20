import { ESLint } from "eslint";
import { describe, expect, it } from "vitest";

import config from "../vite.config";

// A layer is linted as one of its existing files, with the code of the test: the borders are checked by the real configuration.
const FILE = {
  bridge: "src/bridge/index.ts",
  domain: "src/domain/index.ts",
  state: "src/state/useVersion.ts",
  ui: "src/ui/Screen.tsx",
  feature: "src/features/about/AboutScreen.tsx",
  // Not an existing file: lintText only needs a path to choose the rules, and the folder is one level deeper.
  nestedFeature: "src/features/about/parts/Part.tsx",
} as const;

async function problems(file: string, code: string): Promise<string[]> {
  const eslint = new ESLint({
    cwd: process.cwd(),
    // A file that does not exist (a nested feature folder) is parsed with the default project.
    overrideConfig: {
      languageOptions: {
        parserOptions: { projectService: { allowDefaultProject: ["src/features/*/parts/*.tsx"] } },
      },
    },
  });
  const [result] = await eslint.lintText(code, { filePath: `${process.cwd()}/${file}` });
  const broken = result?.messages.find((message) => message.fatal);
  if (broken) throw new Error(`${file} could not be linted: ${broken.message}`);
  return (result?.messages ?? [])
    .filter((message) => message.ruleId === "layers/imports")
    .map((message) => message.message);
}

describe("the layers of the interface (ADR 0003)", () => {
  it("E01-C40 only the bridge may import the Tauri API", async () => {
    const code = 'import { invoke } from "@tauri-apps/api/core";\nexport const x = invoke;\n';
    expect(await problems(FILE.bridge, code)).toEqual([]);
    for (const file of [FILE.domain, FILE.state, FILE.ui, FILE.feature]) {
      expect(await problems(file, code), file).not.toEqual([]);
    }
  });

  it("E01-C40 a layer may not import a layer above it", async () => {
    const wrong: [string, string][] = [
      [FILE.bridge, 'import "../state/useVersion";'],
      [FILE.domain, 'import "../bridge";'],
      [FILE.state, 'import "../ui/Screen";'],
      [FILE.ui, 'import "../state/useVersion";'],
      [FILE.ui, 'import "../features/about/AboutScreen";'],
      [FILE.feature, 'import "../../app/App";'],
    ];
    for (const [file, code] of wrong) {
      expect(await problems(file, code), `${file}: ${code}`).not.toEqual([]);
    }
  });

  it("E01-C40 a feature may not import another feature", async () => {
    expect(await problems(FILE.feature, 'import "../chat/ChatScreen";')).not.toEqual([]);
  });

  it("E01-C40 the allowed lines are not reported", async () => {
    const right: [string, string][] = [
      [FILE.feature, 'import "../../ui/Screen";\nimport "../../state/useVersion";'],
      [FILE.state, 'import "../bridge";\nimport "../domain";'],
      [FILE.ui, 'import "react";'],
    ];
    for (const [file, code] of right) {
      expect(await problems(file, code), `${file}: ${code}`).toEqual([]);
    }
  });

  it("E01-C43 a path that goes up to the features folder does not hide another feature", async () => {
    const wrong = [
      'import "../../features/chat/ChatScreen";',
      'export * from "../chat/ChatScreen";',
      'export { x } from "../chat/ChatScreen";',
    ];
    for (const code of wrong) {
      expect(await problems(FILE.feature, code), code).not.toEqual([]);
    }
    expect(await problems(FILE.nestedFeature, 'import "../../chat/ChatScreen";')).not.toEqual([]);
    expect(await problems(FILE.nestedFeature, 'import "../AboutScreen";')).toEqual([]);
    expect(await problems(FILE.nestedFeature, 'import "../../../ui/Screen";')).toEqual([]);
  });

  it("E01-C43 app is not imported from a nested feature folder", async () => {
    expect(await problems(FILE.nestedFeature, 'import "../../../app/App";')).not.toEqual([]);
  });

  it("E01-C43 a dynamic import or require of the Tauri API is reported outside the bridge", async () => {
    for (const code of [
      'export const x = import("@tauri-apps/api/core");',
      'const x = require("@tauri-apps/api/core");',
    ]) {
      for (const file of [FILE.domain, FILE.state, FILE.ui, FILE.feature]) {
        expect(await problems(file, code), `${file}: ${code}`).not.toEqual([]);
      }
      expect(await problems(FILE.bridge, code), code).toEqual([]);
    }
  });

  it("E01-C43 the domain layer is plain TypeScript without React", async () => {
    expect(await problems(FILE.domain, 'import { useState } from "react";')).not.toEqual([]);
    expect(
      await problems(FILE.domain, 'import type { VersionInfo } from "../generated/VersionInfo";'),
    ).toEqual([]);
  });

  it("E01-C43 a layer imports a layer above it by a dynamic import too", async () => {
    expect(await problems(FILE.ui, 'export const x = import("../state/useVersion");')).not.toEqual(
      [],
    );
  });
});

describe("the interface test run", () => {
  it("E01-C41 a test has more time than the default, so that a slow runner does not fail the first lint", () => {
    expect(config.test?.testTimeout).toBeGreaterThanOrEqual(30_000);
  });
});
