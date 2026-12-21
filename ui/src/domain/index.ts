/** What the interface knows about the core, in plain TypeScript (no React, no bridge). */
export type { VersionInfo } from "../generated/VersionInfo";
export type { EventView } from "../generated/EventView";
export { EMPTY, apply, restore, save } from "./conversation";
export type { Conversation, Item, SessionEvent, ToolStatus } from "./conversation";
