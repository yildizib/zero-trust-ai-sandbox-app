import { invoke } from "@tauri-apps/api/core";

import type { EventView } from "../generated/EventView";
import type { VersionInfo } from "../generated/VersionInfo";

/** The version of the core. Every command of the core has one typed function here and nowhere else. */
export function getVersion(): Promise<VersionInfo> {
  return invoke<VersionInfo>("app_version");
}

/** Hands a message of the user to the session. */
export function sendMessage(text: string): Promise<null> {
  return invoke<null>("send_message", { text });
}

/** The events of the session after the number `after`; `0` gives all of them. */
export function eventsAfter(after: number): Promise<EventView[]> {
  return invoke<EventView[]>("events_after", { after });
}
