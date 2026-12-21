import { describe, expect, it } from "vitest";

import { EMPTY, apply, restore, save, type SessionEvent } from "./conversation";

const event = (sequence: number, typeName: string, content: unknown): SessionEvent => ({
  sequence,
  typeName,
  content,
});
const user = (n: number, text: string) => event(n, "conversation.user_message", { text });
const delta = (n: number, text: string) => event(n, "conversation.assistant_delta", { text });
const answer = (n: number, text: string, complete = true) =>
  event(n, "conversation.assistant_text", { text, complete });
const call = (n: number, callId: string) =>
  event(n, "conversation.tool_call", { call_id: callId, name: "test.fixed", arguments: "{}" });
const result = (n: number, callId: string, ok: boolean, text: string) =>
  event(n, "conversation.tool_result", { call_id: callId, name: "test.fixed", ok, result: text });

describe("the conversation the window shows", () => {
  it("E02-C18 streamed text changes only the last message", () => {
    const before = apply(EMPTY, [user(1, "hi"), delta(2, "Hel")]);
    const after = apply(before, [delta(3, "lo")]);
    expect(after.items).toHaveLength(2);
    expect(after.items[0]).toBe(before.items[0]);
    expect(after.items[1]).not.toBe(before.items[1]);
    expect(after.items[1]).toMatchObject({ kind: "assistant", text: "Hello", complete: false });
  });

  it("E02-C18 the complete answer replaces the streamed text and closes the message", () => {
    const streamed = apply(EMPTY, [user(1, "hi"), delta(2, "Hel"), delta(3, "lo")]);
    const done = apply(streamed, [answer(4, "Hello")]);
    expect(done.items).toHaveLength(2);
    expect(done.items[0]).toBe(streamed.items[0]);
    expect(done.items[1]).toMatchObject({ text: "Hello", complete: true });
  });

  it("E02-C18 a stopped answer stays in the list as an unfinished message", () => {
    const stopped = apply(EMPTY, [user(1, "hi"), delta(2, "Hel"), answer(3, "Hel", false)]);
    expect(stopped.items[1]).toMatchObject({ text: "Hel", complete: false });
  });

  it("E02-C19 a tool call card goes from requested to done", () => {
    const asked = apply(EMPTY, [user(1, "go"), call(2, "c1")]);
    expect(asked.items[1]).toMatchObject({ kind: "tool", status: "requested", result: null });
    const done = apply(asked, [result(3, "c1", true, '"fixed"')]);
    expect(done.items[1]).toMatchObject({ status: "done", result: '"fixed"' });
    expect(done.items[0]).toBe(asked.items[0]);
  });

  it("E02-C19 a refused tool call card says it was refused, whatever the reason", () => {
    for (const code of ["denied", "needs_approval", "invalid_args"]) {
      const refused = apply(EMPTY, [call(1, "c1"), result(2, "c1", false, code)]);
      expect(refused.items[0], code).toMatchObject({ status: "refused", result: code });
    }
  });

  it("E02-C19 a call that ran and did not finish is failed, not refused", () => {
    for (const code of ["timeout", "plugin_crash"]) {
      const failed = apply(EMPTY, [call(1, "c1"), result(2, "c1", false, code)]);
      expect(failed.items[0], code).toMatchObject({ status: "failed" });
    }
  });

  it("E02-C19 a result changes only the card of its own call", () => {
    const both = apply(EMPTY, [call(1, "c1"), call(2, "c2"), result(3, "c2", true, "x")]);
    expect(both.items[0]).toMatchObject({ callId: "c1", status: "requested" });
    expect(both.items[1]).toMatchObject({ callId: "c2", status: "done" });
  });

  it("E02-C20 events that arrive twice are applied once", () => {
    const events = [user(1, "hi"), delta(2, "a"), delta(3, "b")];
    const once = apply(EMPTY, events);
    const twice = apply(once, events);
    expect(twice).toBe(once);
    expect(twice.items[1]).toMatchObject({ text: "ab" });
  });

  it("E02-C20 after a reload the view continues from the last event number", () => {
    const first = apply(EMPTY, [user(1, "hi"), delta(2, "a")]);
    const reloaded = restore(save(first));
    expect(reloaded.lastSequence).toBe(2);
    // The core sends everything after 2; the overlap with what was shown is skipped.
    const continued = apply(reloaded, [delta(2, "a"), delta(3, "b"), answer(4, "ab")]);
    const direct = apply(EMPTY, [user(1, "hi"), delta(2, "a"), delta(3, "b"), answer(4, "ab")]);
    expect(continued).toEqual(direct);
  });

  it("E02-C20 a missing event stops the run and asks for a new start instead of guessing", () => {
    const start = apply(EMPTY, [user(1, "hi")]);
    const jumped = apply(start, [delta(3, "b"), delta(4, "c")]);
    expect(jumped.gap).toBe(true);
    expect(jumped.lastSequence).toBe(1);
    expect(jumped.items).toEqual(start.items);
    // The event that was missing arrives later: the run goes on and the gap closes.
    const healed = apply(jumped, [delta(2, "a"), delta(3, "b"), delta(4, "c")]);
    expect(healed.gap).toBe(false);
    expect(healed.items[1]).toMatchObject({ text: "abc" });
  });

  it("E02-C20 events that arrive out of order are applied in order", () => {
    const sorted = apply(EMPTY, [delta(3, "b"), user(1, "hi"), delta(2, "a")]);
    expect(sorted.gap).toBe(false);
    expect(sorted.items[1]).toMatchObject({ text: "ab" });
  });

  it("E02-C20 a damaged saved copy gives an empty conversation", () => {
    for (const saved of [null, "", "{", "[]", '{"lastSequence":"x","items":[]}']) {
      expect(restore(saved)).toEqual(EMPTY);
    }
  });

  it("events of other types do not change the list but move the event number", () => {
    const changed = apply(EMPTY, [event(1, "session.state_changed", { to: "idle" })]);
    expect(changed.items).toEqual([]);
    expect(changed.lastSequence).toBe(1);
  });
});
