import js from "@eslint/js";
import { posix } from "node:path";

import globals from "globals";
import tseslint from "typescript-eslint";

// The layers of the interface (docs/architecture/adr/0003-interface-layers.md): generated -> domain -> bridge -> state
// -> ui -> features -> app. What each layer may import is listed here; everything else is reported.
const ALLOWED = {
  generated: [],
  domain: ["generated"],
  bridge: ["generated", "domain"],
  state: ["generated", "domain", "bridge"],
  ui: ["generated", "domain"],
  features: ["generated", "domain", "bridge", "state", "ui"],
  app: ["generated", "domain", "bridge", "state", "ui", "features"],
};
const WHERE = /\/src\/(generated|domain|bridge|state|ui|features|app)(?:\/([^/]+)\/)?/;

/** The layer of a file path, and for a feature its name. */
function locate(path) {
  const found = WHERE.exec(path.replaceAll("\\", "/"));
  return found
    ? { layer: found[1], feature: found[1] === "features" ? found[2] : undefined }
    : undefined;
}

/** Why `source`, imported by a file in `from`, breaks a border; nothing when it does not. */
function violation(from, directory, source) {
  if (source.startsWith("@tauri-apps/") && from.layer !== "bridge") {
    return "Only src/bridge talks to the core (ADR 0003).";
  }
  if (
    (source === "react" ||
      source.startsWith("react/") ||
      source === "react-dom" ||
      source.startsWith("react-dom/")) &&
    (from.layer === "domain" || from.layer === "generated")
  ) {
    return `${from.layer} is plain TypeScript, without React (ADR 0003).`;
  }
  if (!source.startsWith(".")) return undefined;
  const target = locate(posix.resolve(directory, source) + "/");
  if (!target) return undefined;
  if (target.layer === from.layer) {
    return target.feature === from.feature
      ? undefined
      : "A feature must not import another feature (ADR 0003).";
  }
  return ALLOWED[from.layer].includes(target.layer)
    ? undefined
    : `${from.layer} must not import from ${target.layer} (ADR 0003).`;
}

const layers = {
  rules: {
    imports: {
      meta: { type: "problem", schema: [], messages: { border: "{{message}}" } },
      create(context) {
        const file = context.filename.replaceAll("\\", "/");
        const from = locate(file);
        if (!from) return {};
        const check = (node, source) => {
          const message =
            typeof source === "string" ? violation(from, posix.dirname(file), source) : undefined;
          if (message) context.report({ node, messageId: "border", data: { message } });
        };
        const literal = (node) => (node?.type === "Literal" ? node.value : undefined);
        return {
          ImportDeclaration: (node) => check(node, literal(node.source)),
          ExportAllDeclaration: (node) => check(node, literal(node.source)),
          ExportNamedDeclaration: (node) => node.source && check(node, literal(node.source)),
          ImportExpression: (node) => check(node, literal(node.source)),
          CallExpression: (node) => {
            if (node.callee.type === "Identifier" && node.callee.name === "require")
              check(node, literal(node.arguments[0]));
          },
        };
      },
    },
  },
};

const boundaries = [
  { files: ["src/**/*.{ts,tsx}"], plugins: { layers }, rules: { "layers/imports": "error" } },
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
