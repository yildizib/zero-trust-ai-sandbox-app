import { useCallback, useEffect, useRef, useState } from "react";

import { eventsAfter, sendMessage } from "../bridge";
import { apply, restore, save, type Conversation } from "../domain";

/** Where the window keeps the conversation across a reload. The core keeps the events; this is only a copy. */
const KEY = "conversation";

/** How often the window asks the core for new events. */
const POLL_MS = 250;

export interface ConversationState {
  conversation: Conversation;
  /** The core did not answer the last time it was asked. */
  failed: boolean;
  send: (text: string) => void;
}

/** The conversation as a state of the interface: continues from the last event number after a reload. */
export function useConversation(): ConversationState {
  const [conversation, setConversation] = useState<Conversation>(() =>
    restore(window.sessionStorage.getItem(KEY)),
  );
  const [failed, setFailed] = useState(false);
  const last = useRef(conversation.lastSequence);

  useEffect(() => {
    let active = true;
    const poll = () => {
      eventsAfter(last.current).then(
        (events) => {
          if (!active) return;
          setFailed(false);
          setConversation((before) => {
            const after = apply(before, events);
            if (after !== before) window.sessionStorage.setItem(KEY, save(after));
            last.current = after.lastSequence;
            return after;
          });
        },
        () => {
          if (active) setFailed(true);
        },
      );
    };
    poll();
    const timer = window.setInterval(poll, POLL_MS);
    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, []);

  const send = useCallback((text: string) => {
    sendMessage(text).catch(() => {
      setFailed(true);
    });
  }, []);

  return { conversation, failed, send };
}
