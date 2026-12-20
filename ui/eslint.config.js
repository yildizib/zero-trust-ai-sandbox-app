import js from "@eslint/js";
import globals from "globals";
import tseslint from "typescript-eslint";

// The layers of the interface (docs/architecture/adr/0003-interface-layers.md). A layer may import only from the
// layers before it: generated -> domain -> bridge -> state -> ui -> features -> app.
const layers = ["domain", "bridge", "state", "ui", "features", "app"];
const above = (layer) => layers.slice(layers.indexOf(layer) + 1);
const tauri = {
  group: ["@tauri-apps/*"],
  message: "Only src/bridge talks to the core.",
};
const towards = (layer) =>
  above(layer).map((upper) => ({
    regex: `^(\\.\\./)+${upper}(/|$)`,
    message: `${layer} must not import from ${upper} (ADR 0003).`,
  }));
const only = (files, patterns) => ({
  files,
  rules: { "no-restricted-imports": ["error", { patterns }] },
});

const boundaries = [
  // Everywhere except the bridge: no direct line to the core.
  only(["src/**/*.{ts,tsx}"], [tauri]),
  only(["src/bridge/**"], towards("bridge")),
  only(
    ["src/domain/**"],
    [
      tauri,
      {
        regex: "^(\\.\\./)+(bridge|state)(/|$)",
        message: "domain is plain TypeScript (ADR 0003).",
      },
      ...towards("domain"),
    ],
  ),
  only(["src/state/**"], [tauri, ...towards("state")]),
  only(
    ["src/ui/**"],
    [
      tauri,
      {
        regex: "^(\\.\\./)+(bridge|state)(/|$)",
        message: "ui knows no core and no state (ADR 0003).",
      },
      ...towards("ui"),
    ],
  ),
  // A screen may not import another screen: from src/features/<a>/ a sibling is `../<b>`, from one folder deeper `../../<b>`.
  only(
    ["src/features/*/*.{ts,tsx}"],
    [
      tauri,
      {
        regex: "^\\.\\./(?!\\.\\./)",
        message: "A feature must not import another feature (ADR 0003).",
      },
      { regex: "^(\\.\\./)+app(/|$)", message: "features must not import app (ADR 0003)." },
    ],
  ),
  only(
    ["src/features/*/*/**/*.{ts,tsx}"],
    [
      tauri,
      {
        regex: "^\\.\\./\\.\\./(?!\\.\\./)(?!(ui|domain|state|bridge)/)",
        message: "A feature must not import another feature (ADR 0003).",
      },
    ],
  ),
  // The bridge is the one place that may import the Tauri API.
  {
    files: ["src/bridge/**"],
    rules: { "no-restricted-imports": ["error", { patterns: towards("bridge") }] },
  },
];

export default tseslint.config(
  { ignores: ["dist", "node_modules", "src/generated"] },
  js.configs.recommended,
  ...tseslint.configs.strictTypeChecked,
  {
    languageOptions: {
      globals: globals.browser,
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
  },
  { files: ["*.js"], ...tseslint.configs.disableTypeChecked },
  ...boundaries,
);
