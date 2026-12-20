import { translate } from "../../ui/i18n/text";
import { useVersion } from "../../state/useVersion";
import { Screen } from "../../ui/Screen";

/** The first and only screen: the version of the core, read from the core. */
export function AboutScreen() {
  const version = useVersion();

  return (
    <Screen title={translate("app.title")}>
      <p>
        {version.kind === "loading" && translate("app.loading")}
        {version.kind === "failed" && translate("app.error")}
        {version.kind === "ready" && translate("app.version", { version: version.info.version })}
      </p>
    </Screen>
  );
}
