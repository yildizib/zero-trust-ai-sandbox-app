import { invoke } from "@tauri-apps/api/core";

import type { VersionInfo } from "../generated/VersionInfo";

/** The version of the core. Every command of the core has one typed function here and nowhere else. */
export function getVersion(): Promise<VersionInfo> {
  return invoke<VersionInfo>("app_version");
}
