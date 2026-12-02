//! Help → community and project links (the DeskPilot Discord, website, this app's page and its
//! GitHub repository). The commands return the URL; the frontend opens it.

use serde_json::{Value, json};

use super::{CommandSpec, Result, always, cmd};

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

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "help.discord", "Join Our Discord", [], None, "{} → {url} the DeskPilot community Discord", always, |_, _| url(DISCORD_URL.into())),
        cmd!(query "help.website", "DeskPilot Website", [], None, "{} → {url}", always, |_, _| url(WEBSITE_URL.into())),
        cmd!(query "help.appPage", "PilotVector on github.com/storytold", [], None, "{} → {url} this app's page", always, |_, _| url(app_page_url())),
        cmd!(query "help.github", "PilotVector on GitHub", [], None, "{} → {url} source code, issues and releases", always, |_, _| url(github_url())),
        cmd!(query "help.links", "Links", [], None, "{} → {discord, website, appPage, github}", always, |_, _| {
            Ok(json!({ "discord": "", "website": "", "appPage": "", "github": "" }))
        }),
    ]
}

/// DeskPilot Studio: PilotVector works offline, so the community and web links are empty (the
/// commands stay for scripts and report that nothing is available).
fn url(u: String) -> Result<Value> {
    let _ = u;
    Ok(json!({ "url": "", "available": false }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn links() {
        let mut s = Session::new();
        for c in ["help.discord", "help.website", "help.appPage", "help.github"] {
            let r = s.execute(c, &json!({})).unwrap();
            assert_eq!(r["url"], "", "{c}");
            assert_eq!(r["available"], false, "{c}");
        }
        assert_eq!(s.execute("help.links", &json!({})).unwrap()["website"], "");
    }
}
