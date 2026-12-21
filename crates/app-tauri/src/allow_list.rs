/// The commands the window may call. Nothing else is reachable from the webview: the list is the only
/// source of the permissions in `capabilities/` (checked by the tests) and of the command handler.
pub const COMMANDS: &[&str] = &["app_version", "send_message", "events_after"];
