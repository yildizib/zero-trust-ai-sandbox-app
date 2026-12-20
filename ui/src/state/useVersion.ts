import { useEffect, useState } from "react";

import { getVersion } from "../bridge";
import type { VersionInfo } from "../domain";

export type VersionState =
  { kind: "loading" } | { kind: "ready"; info: VersionInfo } | { kind: "failed" };

/** The version of the core as a state of the interface. */
export function useVersion(): VersionState {
  const [state, setState] = useState<VersionState>({ kind: "loading" });

  useEffect(() => {
    getVersion().then(
      (info) => {
        setState({ kind: "ready", info });
      },
      () => {
        setState({ kind: "failed" });
      },
    );
  }, []);

  return state;
}
