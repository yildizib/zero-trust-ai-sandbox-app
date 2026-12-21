import { useState, type SyntheticEvent } from "react";

import { useConversation } from "../../state/useConversation";
import { ChatItem } from "../../ui/ChatItem";
import { translate } from "../../ui/i18n/text";
import { Screen } from "../../ui/Screen";

/** The conversation with the model: the messages, the tool cards and a field to write in. */
export function ChatScreen() {
  const { conversation, failed, send } = useConversation();
  const [draft, setDraft] = useState("");

  const submit = (event: SyntheticEvent) => {
    event.preventDefault();
    const text = draft.trim();
    if (text === "") return;
    send(text);
    setDraft("");
  };

  return (
    <Screen title={translate("app.title")}>
      {failed && <p role="alert">{translate("chat.failed")}</p>}
      {conversation.gap && <p>{translate("chat.gap")}</p>}
      <section>
        {conversation.items.map((item) => (
          <ChatItem key={item.id} item={item} />
        ))}
      </section>
      <form onSubmit={submit}>
        <input
          value={draft}
          placeholder={translate("chat.placeholder")}
          onChange={(event) => {
            setDraft(event.target.value);
          }}
        />
        <button type="submit">{translate("chat.send")}</button>
      </form>
    </Screen>
  );
}
