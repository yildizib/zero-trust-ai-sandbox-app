import { memo } from "react";

import type { Item } from "../domain";
import { translate } from "./i18n/text";

/** One message or tool card. Memoised: an item that did not change is not drawn again while the last one streams. */
export const ChatItem = memo(function ChatItem({ item }: { item: Item }) {
  if (item.kind === "user") {
    return (
      <article>
        <strong>{translate("chat.you")}</strong>
        <p>{item.text}</p>
      </article>
    );
  }
  if (item.kind === "assistant") {
    return (
      <article>
        <strong>{translate("chat.assistant")}</strong>
        <p>{item.text}</p>
      </article>
    );
  }
  return (
    <article data-status={item.status}>
      <strong>{translate("tool.card", { name: item.name })}</strong>
      <p>
        {item.status === "requested" && translate("tool.requested")}
        {item.status === "done" && translate("tool.done")}
        {item.status === "refused" && translate("tool.refused", { reason: item.result ?? "" })}
        {item.status === "failed" && translate("tool.failed", { reason: item.result ?? "" })}
      </p>
    </article>
  );
});
