/** An event of a session as the core sends it to the window. */
export interface SessionEvent {
  sequence: number;
  typeName: string;
  content: unknown;
}

/** How far a tool call has come. A refused call never ran; a failed one ran and did not finish. */
export type ToolStatus = "requested" | "done" | "refused" | "failed";

export type Item =
  | { kind: "user"; id: number; text: string }
  | { kind: "assistant"; id: number; text: string; complete: boolean }
  | {
      kind: "tool";
      id: number;
      callId: string;
      name: string;
      arguments: string;
      status: ToolStatus;
      result: string | null;
    };

/** What the window shows of a session, built only from the events the core sent. */
export interface Conversation {
  /** Sequence number of the last event applied; the next one must be this plus one. */
  lastSequence: number;
  items: readonly Item[];
  /** Set when an event is missing: the window must ask the core again from `lastSequence`. */
  gap: boolean;
}

export const EMPTY: Conversation = { lastSequence: 0, items: [], gap: false };

/** Codes of a tool call that was refused before it ran (design 2.4). */
const REFUSALS: ReadonlySet<string> = new Set(["denied", "needs_approval", "invalid_args"]);

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const text = (content: Record<string, unknown>, key: string): string =>
  typeof content[key] === "string" ? content[key] : "";

function applyOne(items: readonly Item[], event: SessionEvent): readonly Item[] {
  const content = isRecord(event.content) ? event.content : {};
  const last = items[items.length - 1];
  switch (event.typeName) {
    case "conversation.user_message":
      return [...items, { kind: "user", id: event.sequence, text: text(content, "text") }];
    case "conversation.assistant_delta":
      // Only the open answer changes; every other item stays the same object.
      if (last?.kind === "assistant" && !last.complete) {
        return [...items.slice(0, -1), { ...last, text: last.text + text(content, "text") }];
      }
      return [
        ...items,
        { kind: "assistant", id: event.sequence, text: text(content, "text"), complete: false },
      ];
    case "conversation.assistant_text": {
      const complete = content.complete === true;
      if (last?.kind === "assistant" && !last.complete) {
        return [...items.slice(0, -1), { ...last, text: text(content, "text"), complete }];
      }
      return [
        ...items,
        { kind: "assistant", id: event.sequence, text: text(content, "text"), complete },
      ];
    }
    case "conversation.tool_call":
      return [
        ...items,
        {
          kind: "tool",
          id: event.sequence,
          callId: text(content, "call_id"),
          name: text(content, "name"),
          arguments: text(content, "arguments"),
          status: "requested",
          result: null,
        },
      ];
    case "conversation.tool_result": {
      const callId = text(content, "call_id");
      const result = text(content, "result");
      const status: ToolStatus =
        content.ok === true ? "done" : REFUSALS.has(result) ? "refused" : "failed";
      return items.map((item) =>
        item.kind === "tool" && item.callId === callId ? { ...item, status, result } : item,
      );
    }
    default:
      // State changes and events of other types are not part of the conversation.
      return items;
  }
}

/**
 * Applies events to a conversation. An event that was applied before is skipped, so the same events can
 * arrive twice (after a reload) without doubling anything. An event that skips a number stops the
 * run and sets `gap`: nothing is guessed.
 */
export function apply(conversation: Conversation, events: readonly SessionEvent[]): Conversation {
  let { lastSequence, items } = conversation;
  let gap = false;
  for (const event of [...events].sort((a, b) => a.sequence - b.sequence)) {
    if (event.sequence <= lastSequence) continue;
    if (event.sequence !== lastSequence + 1) {
      gap = true;
      break;
    }
    items = applyOne(items, event);
    lastSequence = event.sequence;
  }
  if (lastSequence === conversation.lastSequence && gap === conversation.gap) return conversation;
  return { lastSequence, items, gap };
}

/** The conversation as text, to keep it across a reload of the window. */
export function save(conversation: Conversation): string {
  return JSON.stringify(conversation);
}

/** Reads what `save` wrote. Anything that does not look like it gives an empty conversation. */
export function restore(saved: string | null): Conversation {
  if (saved === null) return EMPTY;
  try {
    const value: unknown = JSON.parse(saved);
    if (isRecord(value) && typeof value.lastSequence === "number" && Array.isArray(value.items)) {
      return { lastSequence: value.lastSequence, items: value.items as Item[], gap: false };
    }
  } catch {
    // A damaged copy is not an error: the core still has every event.
  }
  return EMPTY;
}
