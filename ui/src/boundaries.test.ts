import { ESLint } from "eslint";
import { describe, expect, it } from "vitest";

// A layer is linted as one of its existing files, with the code of the test: the borders are checked by the real configuration.
const FILE = {
  bridge: "src/bridge/index.ts",
  domain: "src/domain/index.ts",
  state: "src/state/useVersion.ts",
  ui: "src/ui/Screen.tsx",
  feature: "src/features/about/AboutScreen.tsx",
} as const;

async function problems(file: string, code: string): Promise<string[]> {
  const eslint = new ESLint({ cwd: process.cwd() });
  const [result] = await eslint.lintText(code, { filePath: `${process.cwd()}/${file}` });
  return (result?.messages ?? [])
    .filter((message) => message.ruleId === "no-restricted-imports")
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
});
