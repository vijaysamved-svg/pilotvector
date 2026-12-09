//! Help → community and project links (the DeskPilot Discord, website, this app's page and its
//! GitHub repository). The commands return the URL; the frontend opens it.


use super::CommandSpec;

/// The app's id on github.com/storytold and GitHub.
pub const APP_ID: &str = "pilotvector";
pub const DISCORD_URL: &str = "https://github.com/storytold";
pub const WEBSITE_URL: &str = "https://github.com/storytold";

/// This app's page on the website.
pub fn app_page_url() -> String {
    format!("{WEBSITE_URL}/apps/{APP_ID}")
}

/// This app's source repository.
pub fn github_url() -> String {
    format!("https://github.com/storytold/{APP_ID}")
}

/// DeskPilot Studio: PilotVector works offline and has no community or web pages, so there are no
/// link commands (Ctrl+K, menus and agents list none).
pub fn specs() -> Vec<CommandSpec> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;
    use serde_json::json;

    #[test]
    fn no_link_commands() {
        let mut s = Session::new();
        for c in ["help.discord", "help.website", "help.appPage", "help.github", "help.links"] {
            assert!(s.execute(c, &json!({})).is_err(), "{c}");
        }
    }
}
