//! The theme store: Spicetify themes' colour schemes, browsed and installed
//! from inside Lantern Music.
//!
//! The themes come from where Spicetify's Marketplace finds them: the
//! official `spicetify/spicetify-themes` collection, and GitHub repositories
//! tagged `spicetify-themes` that publish a Marketplace `manifest.json`,
//! less the repositories on the Marketplace's blacklist. Each manifest names
//! a theme's `color.ini`; that file is the only one fetched. A theme's CSS
//! and JavaScript (`usercss`, `include`) are never downloaded, since they
//! cannot apply to Lantern Music and would be code from strangers.
//!
//! Everything read from the network is bounded and checked:
//! - only HTTPS, from `raw.githubusercontent.com` under the theme's own
//!   owner, the owner's `github.io` site, and GitHub's search API;
//! - redirects are not followed;
//! - every body has a size limit, and manifests and lists a count limit;
//! - names and descriptions are cut short and stripped of control
//!   characters before they are shown.

use std::collections::{HashMap, HashSet};

use reqwest::Url;

use crate::model::Loadable;
use crate::spicetify::{self, Scheme};

pub const OFFICIAL_REPO: &str = "spicetify/spicetify-themes";
const OFFICIAL_BRANCH: &str = "master";
const SEARCH_URL: &str = "https://api.github.com/search/repositories?q=topic:spicetify-themes&sort=stars&order=desc&per_page=60";
const BLACKLIST_URL: &str =
    "https://raw.githubusercontent.com/spicetify/marketplace/main/resources/blacklist.json";
const RAW_HOST: &str = "raw.githubusercontent.com";

const MAX_MANIFEST_BYTES: usize = 128 * 1024;
const MAX_LIST_BYTES: usize = 1024 * 1024;
/// The most themes one manifest contributes; the official one has about 20.
const MAX_THEMES_PER_MANIFEST: usize = 40;
/// Community repositories whose manifests are fetched, most starred first.
const MAX_COMMUNITY_REPOS: usize = 60;
/// Manifests fetched at once.
const PARALLEL_FETCHES: usize = 8;
const MAX_NAME_CHARS: usize = 60;
const MAX_DESCRIPTION_CHARS: usize = 240;
const MAX_AUTHORS: usize = 6;

/// One theme in the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreTheme {
    pub name: String,
    pub description: String,
    pub authors: Vec<String>,
    /// `owner/name` of the GitHub repository it comes from.
    pub repo: String,
    pub stars: u32,
    /// From the official `spicetify/spicetify-themes` collection.
    pub official: bool,
    /// The theme's `color.ini`, checked by [`allowed_url`].
    pub schemes_url: String,
}

impl StoreTheme {
    /// Tells themes apart: one repository can hold several.
    pub fn key(&self) -> String {
        format!("{}#{}", self.repo, self.name)
    }

    /// Whether the filter text appears in the name, description, authors or
    /// repository, ignoring case.
    pub fn matches(&self, filter: &str) -> bool {
        let filter = filter.trim().to_lowercase();
        filter.is_empty()
            || [&self.name, &self.description, &self.repo]
                .into_iter()
                .chain(&self.authors)
                .any(|text| text.to_lowercase().contains(&filter))
    }
}

/// What the store dialog shows, kept for the session so reopening it does not
/// fetch everything again.
#[derive(Debug, Default)]
pub struct StoreState {
    pub catalog: Loadable<Vec<StoreTheme>>,
    pub filter: String,
    /// Each theme's schemes, by [`StoreTheme::key`], once asked for.
    pub schemes: HashMap<String, Loadable<Vec<Scheme>>>,
    /// Palette file names installed this session.
    pub installed: HashSet<String>,
}

/// Text from the network, made safe to show: control characters dropped,
/// whitespace collapsed and the length bounded.
fn clean_text(text: &str, max: usize) -> String {
    let words: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let joined = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if joined.chars().count() > max {
        let mut cut: String = joined.chars().take(max.saturating_sub(1)).collect();
        cut.push('…');
        cut
    } else {
        joined
    }
}

/// `owner/name`, with only the characters GitHub allows in either.
pub fn valid_repo(repo: &str) -> bool {
    let mut parts = repo.split('/');
    let (Some(owner), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let part_ok = |part: &str| {
        !part.is_empty()
            && part.len() <= 100
            && part != "."
            && part != ".."
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
    };
    part_ok(owner) && part_ok(name)
}

fn valid_branch(branch: &str) -> bool {
    !branch.is_empty()
        && branch.len() <= 100
        && !branch
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        && branch
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'/'))
}

/// Whether `url` is one the store may fetch a theme's file from: HTTPS with
/// no credentials or port, on `raw.githubusercontent.com` under the owner
/// of `repo`, or on the owner's own `github.io` site.
pub fn allowed_url(url: &Url, repo: &str) -> bool {
    let Some(owner) = repo.split('/').next().map(str::to_ascii_lowercase) else {
        return false;
    };
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return false;
    }
    let Some(host) = url.host_str().map(str::to_ascii_lowercase) else {
        return false;
    };
    if host == RAW_HOST {
        let first = url
            .path_segments()
            .and_then(|mut segments| segments.next())
            .map(str::to_ascii_lowercase);
        return first.as_deref() == Some(owner.as_str());
    }
    host == format!("{owner}.github.io")
}

/// Where a manifest's `schemes` entry points: an absolute URL, or a path in
/// the repository at `branch`. `None` unless [`allowed_url`] accepts it and a
/// relative path stays inside the repository.
pub fn resolve_schemes(schemes: &str, repo: &str, branch: &str) -> Option<String> {
    if !valid_repo(repo) || !valid_branch(branch) {
        return None;
    }
    let root = format!("https://{RAW_HOST}/{repo}/{branch}/");
    let url = if schemes.contains("://") {
        Url::parse(schemes).ok()?
    } else {
        if schemes.starts_with('/') || schemes.split(['/', '\\']).any(|part| part == "..") {
            return None;
        }
        let url = Url::parse(&root).ok()?.join(schemes).ok()?;
        if !url.as_str().starts_with(&root) {
            return None;
        }
        url
    };
    allowed_url(&url, repo).then(|| url.to_string())
}

/// The themes in a Marketplace `manifest.json`: one object, or a list of them.
pub fn parse_manifest(
    text: &str,
    repo: &str,
    branch: &str,
    stars: u32,
    official: bool,
) -> Vec<StoreTheme> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let entries = match value {
        serde_json::Value::Array(entries) => entries,
        object @ serde_json::Value::Object(_) => vec![object],
        _ => return Vec::new(),
    };
    entries
        .iter()
        .filter_map(|entry| {
            let field = |key: &str| entry.get(key).and_then(serde_json::Value::as_str);
            let name = clean_text(field("name")?, MAX_NAME_CHARS);
            if name.is_empty() {
                return None;
            }
            let schemes_url = resolve_schemes(field("schemes")?, repo, branch)?;
            let authors = entry
                .get("authors")
                .and_then(serde_json::Value::as_array)
                .map(|authors| {
                    authors
                        .iter()
                        .filter_map(|author| author.get("name")?.as_str())
                        .map(|author| clean_text(author, MAX_NAME_CHARS))
                        .filter(|author| !author.is_empty())
                        .take(MAX_AUTHORS)
                        .collect()
                })
                .unwrap_or_default();
            Some(StoreTheme {
                description: clean_text(field("description").unwrap_or(""), MAX_DESCRIPTION_CHARS),
                name,
                authors,
                repo: repo.to_owned(),
                stars,
                official,
                schemes_url,
            })
        })
        .take(MAX_THEMES_PER_MANIFEST)
        .collect()
}

/// A repository found by GitHub's topic search.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub repo: String,
    pub branch: String,
    pub stars: u32,
}

/// The repositories in a GitHub search response, archived ones left out.
pub fn parse_search(text: &str) -> Vec<Found> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(items) = value.get("items").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter(|item| {
            !item
                .get("archived")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false)
        })
        .filter_map(|item| {
            let repo = item.get("full_name")?.as_str()?;
            let branch = item.get("default_branch")?.as_str()?;
            (valid_repo(repo) && valid_branch(branch)).then(|| Found {
                repo: repo.to_owned(),
                branch: branch.to_owned(),
                stars: item
                    .get("stargazers_count")
                    .and_then(serde_json::Value::as_u64)
                    .map_or(0, |stars| u32::try_from(stars).unwrap_or(u32::MAX)),
            })
        })
        .take(MAX_COMMUNITY_REPOS)
        .collect()
}

/// The Marketplace blacklist's repositories, as lowercase `owner/name`.
pub fn parse_blacklist(text: &str) -> Option<HashSet<String>> {
    let value = serde_json::from_str::<serde_json::Value>(text).ok()?;
    let repos = value.get("repos")?.as_array()?;
    Some(
        repos
            .iter()
            .filter_map(serde_json::Value::as_str)
            .filter_map(|url| {
                let path = url.trim().strip_prefix("https://github.com/")?;
                let repo = path.trim_end_matches('/').to_ascii_lowercase();
                valid_repo(&repo).then_some(repo)
            })
            .collect(),
    )
}

/// The store's own HTTP client: the configured proxy, no redirects.
pub fn client(proxy: &crate::settings::ProxyConfig) -> Result<reqwest::Client, String> {
    crate::http::build_store_client(proxy)
}

/// GETs `url` as text, refusing redirects, error statuses and bodies over
/// `max` bytes.
async fn get_text(client: &reqwest::Client, url: &str, max: usize) -> Result<String, String> {
    let mut request = client.get(url);
    if url.starts_with("https://api.github.com/") {
        request = request
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
    }
    let mut response = request
        .send()
        .await
        .map_err(|error| error.without_url().to_string())?;
    let status = response.status();
    if status == reqwest::StatusCode::FORBIDDEN || status == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err("GitHub is limiting requests. Try again in a minute.".into());
    }
    if !status.is_success() {
        return Err(format!("the server answered {status}"));
    }
    if response
        .content_length()
        .is_some_and(|length| length > max as u64)
    {
        return Err("the file is larger than a theme's should be".into());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| error.without_url().to_string())?
    {
        body.extend_from_slice(&chunk);
        if body.len() > max {
            return Err("the file is larger than a theme's should be".into());
        }
    }
    String::from_utf8(body).map_err(|_| "the file is not text".into())
}

/// The store's themes: the official collection first, then community themes
/// by stars. Community themes are left out when the blacklist cannot be read,
/// so a blacklisted repository never shows.
pub async fn fetch_catalog(client: &reqwest::Client) -> Result<Vec<StoreTheme>, String> {
    use futures_util::StreamExt;

    let official_url =
        format!("https://{RAW_HOST}/{OFFICIAL_REPO}/{OFFICIAL_BRANCH}/manifest.json");
    let (official, blacklist, search) = tokio::join!(
        get_text(client, &official_url, MAX_MANIFEST_BYTES),
        get_text(client, BLACKLIST_URL, MAX_LIST_BYTES),
        get_text(client, SEARCH_URL, MAX_LIST_BYTES),
    );
    let mut themes = match &official {
        Ok(text) => parse_manifest(text, OFFICIAL_REPO, OFFICIAL_BRANCH, 0, true),
        Err(error) => {
            log::warn!("couldn't load the official Spicetify themes: {error}");
            Vec::new()
        }
    };
    let blacklist = blacklist.ok().and_then(|text| parse_blacklist(&text));
    let community = match (&search, &blacklist) {
        (Ok(text), Some(blacklist)) => parse_search(text)
            .into_iter()
            .filter(|found| {
                let repo = found.repo.to_ascii_lowercase();
                repo != OFFICIAL_REPO && !blacklist.contains(&repo)
            })
            .collect(),
        (Err(error), _) => {
            log::warn!("couldn't search for Spicetify themes: {error}");
            Vec::new()
        }
        (_, None) => {
            log::warn!("couldn't read the Spicetify blacklist; community themes left out");
            Vec::new()
        }
    };
    let mut fetched: Vec<StoreTheme> = futures_util::stream::iter(community)
        .map(|found| async move {
            let url = format!(
                "https://{RAW_HOST}/{}/{}/manifest.json",
                found.repo, found.branch
            );
            match get_text(client, &url, MAX_MANIFEST_BYTES).await {
                Ok(text) => parse_manifest(&text, &found.repo, &found.branch, found.stars, false),
                Err(_) => Vec::new(),
            }
        })
        .buffer_unordered(PARALLEL_FETCHES)
        .flat_map(futures_util::stream::iter)
        .collect()
        .await;
    fetched.sort_by(|a, b| b.stars.cmp(&a.stars).then_with(|| a.name.cmp(&b.name)));
    themes.extend(fetched);
    if themes.is_empty() {
        return Err(official
            .err()
            .or(search.err())
            .unwrap_or_else(|| "no themes were found".into()));
    }
    Ok(themes)
}

/// A theme's colour schemes, read from its `color.ini`.
pub async fn fetch_schemes(
    client: &reqwest::Client,
    theme: &StoreTheme,
) -> Result<Vec<Scheme>, String> {
    // Checked again here: a theme handed in from elsewhere must not reach
    // another host.
    let url = Url::parse(&theme.schemes_url).map_err(|error| error.to_string())?;
    if !allowed_url(&url, &theme.repo) {
        return Err("the theme's colours are not on GitHub".into());
    }
    let text = get_text(client, url.as_str(), spicetify::MAX_INI_BYTES as usize).await?;
    let schemes = spicetify::parse_color_ini(&text);
    if schemes.is_empty() {
        return Err("the theme has no colour schemes Lantern Music can use".into());
    }
    Ok(schemes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repos_and_branches_are_plain_names() {
        assert!(valid_repo("catppuccin/spicetify"));
        assert!(valid_repo("Comfy-Themes/Spicetify"));
        assert!(!valid_repo("../etc"));
        assert!(!valid_repo("a/b/c"));
        assert!(!valid_repo("a/.."));
        assert!(!valid_repo("a b/c"));
        assert!(valid_branch("main"));
        assert!(valid_branch("release/v2"));
        assert!(!valid_branch("../x"));
        assert!(!valid_branch("a//b"));
    }

    #[test]
    fn schemes_resolve_inside_the_repository() {
        assert_eq!(
            resolve_schemes("catppuccin/color.ini", "catppuccin/spicetify", "main").as_deref(),
            Some(
                "https://raw.githubusercontent.com/catppuccin/spicetify/main/catppuccin/color.ini"
            )
        );
        assert_eq!(resolve_schemes("../other/color.ini", "a/b", "main"), None);
        assert_eq!(
            resolve_schemes("x/../../../c/d/main/color.ini", "a/b", "main"),
            None
        );
        assert_eq!(resolve_schemes("/a/b/main/color.ini", "a/b", "main"), None);
    }

    #[test]
    fn absolute_schemes_stay_with_the_owner() {
        let ok = |url: &str| resolve_schemes(url, "nimsandu/spicetify-bloom", "main").is_some();
        assert!(ok(
            "https://nimsandu.github.io/spicetify-bloom/src/color.ini"
        ));
        assert!(ok(
            "https://raw.githubusercontent.com/nimsandu/other/main/color.ini"
        ));
        assert!(!ok("http://nimsandu.github.io/color.ini"), "HTTPS only");
        assert!(!ok("https://evil.example/color.ini"));
        assert!(!ok("https://someoneelse.github.io/color.ini"));
        assert!(!ok(
            "https://raw.githubusercontent.com/someoneelse/x/main/color.ini"
        ));
        assert!(!ok("https://nimsandu.github.io:8443/color.ini"));
        assert!(!ok("https://user:pass@nimsandu.github.io/color.ini"));
        assert!(!ok("https://nimsandu.github.io.evil.example/color.ini"));
        assert!(!ok("file:///etc/passwd"));
    }

    const OFFICIAL: &str = r#"[
        {"name": "Sleek", "description": "Sleek\nthemes", "schemes": "Sleek/color.ini",
         "usercss": "Sleek/user.css", "authors": [{"name": "harbassan"}], "tags": ["latest"]},
        {"name": "NoSchemes", "usercss": "x.css"},
        {"name": "Outside", "schemes": "https://evil.example/color.ini"},
        {"name": "", "schemes": "x/color.ini"}
    ]"#;

    #[test]
    fn manifests_keep_only_themes_with_reachable_schemes() {
        let themes = parse_manifest(OFFICIAL, OFFICIAL_REPO, OFFICIAL_BRANCH, 0, true);
        assert_eq!(themes.len(), 1);
        let sleek = &themes[0];
        assert_eq!(sleek.name, "Sleek");
        assert_eq!(
            sleek.description, "Sleek themes",
            "control characters dropped"
        );
        assert_eq!(sleek.authors, ["harbassan"]);
        assert!(sleek.official);
        assert!(
            sleek
                .schemes_url
                .ends_with("/spicetify/spicetify-themes/master/Sleek/color.ini")
        );
    }

    #[test]
    fn a_single_object_manifest_is_read() {
        let bloom = r#"{"name": "Bloom", "schemes": "https://nimsandu.github.io/spicetify-bloom/src/color.ini",
            "include": ["https://nimsandu.github.io/spicetify-bloom/src/theme.js"]}"#;
        let themes = parse_manifest(bloom, "nimsandu/spicetify-bloom", "main", 680, false);
        assert_eq!(themes.len(), 1);
        assert_eq!(themes[0].stars, 680);
        assert!(
            !format!("{themes:?}").contains("theme.js"),
            "scripts are never kept"
        );
        assert!(parse_manifest("not json", "a/b", "main", 0, false).is_empty());
        assert!(parse_manifest("42", "a/b", "main", 0, false).is_empty());
    }

    #[test]
    fn long_or_many_entries_are_bounded() {
        let long = "x".repeat(10_000);
        let entries: Vec<String> = (0..MAX_THEMES_PER_MANIFEST + 10)
            .map(|i| format!(r#"{{"name": "{long}{i}", "description": "{long}", "schemes": "t{i}/color.ini"}}"#))
            .collect();
        let themes = parse_manifest(&format!("[{}]", entries.join(",")), "a/b", "main", 0, false);
        assert_eq!(themes.len(), MAX_THEMES_PER_MANIFEST);
        assert!(themes[0].name.chars().count() <= MAX_NAME_CHARS);
        assert!(themes[0].description.chars().count() <= MAX_DESCRIPTION_CHARS);
    }

    #[test]
    fn search_results_skip_archived_and_odd_repositories() {
        let search = r#"{"total_count": 3, "items": [
            {"full_name": "catppuccin/spicetify", "default_branch": "main", "stargazers_count": 607},
            {"full_name": "old/theme", "default_branch": "main", "stargazers_count": 9, "archived": true},
            {"full_name": "bad/../x", "default_branch": "main", "stargazers_count": 1}
        ]}"#;
        assert_eq!(
            parse_search(search),
            [Found {
                repo: "catppuccin/spicetify".into(),
                branch: "main".into(),
                stars: 607
            }]
        );
        assert!(parse_search("{}").is_empty());
    }

    #[test]
    fn blacklist_entries_become_repositories() {
        let list = parse_blacklist(
            r#"{"repos": ["// for old versions:", "https://github.com/FoxRefire/SpiceDL", "https://github.com/a/b/"]}"#,
        )
        .unwrap();
        assert!(list.contains("foxrefire/spicedl"));
        assert!(list.contains("a/b"));
        assert_eq!(list.len(), 2);
        assert!(
            parse_blacklist("[]").is_none(),
            "an unreadable list is not an empty one"
        );
    }

    #[test]
    fn the_filter_searches_names_authors_and_repositories() {
        let theme = StoreTheme {
            name: "Catppuccin".into(),
            description: "Soothing pastel".into(),
            authors: vec!["Catppuccin Org".into()],
            repo: "catppuccin/spicetify".into(),
            stars: 1,
            official: false,
            schemes_url: String::new(),
        };
        assert!(theme.matches(""));
        assert!(theme.matches("PASTEL"));
        assert!(theme.matches("org"));
        assert!(!theme.matches("nord"));
    }
}
