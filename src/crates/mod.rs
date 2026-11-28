//! # Lists owned crates

use crate::utils;
use serde::Deserialize;
use std::collections::BTreeMap;

/// API URL for listing crates.
const URL_CRATES_API: &str = "https://crates.io/api/v1/crates";
const URL_CRATES: &str = "https://crates.io/crates/";
const URL_SHIELDS_CRATES: &str = "https://img.shields.io/crates/v/";

/// Prefix for identifying repositories on GitHub.
const GITHUB_PREFIX: &str = "https://github.com/";

#[derive(Deserialize)]
struct CratesResponse {
    crates: Vec<Crate>,
    meta: Meta,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Crate {
    pub name: String,
    pub max_version: String,
    pub description: String,
    pub repository: String,
}

#[derive(Deserialize)]
struct Meta {
    next_page: Option<String>,
}

pub fn get_crates(user_id: &str, page_size: usize) -> Vec<Crate> {
    let user_agent = format!(
        "{0}/{1} (https://crates.io/{0})",
        utils::CREATE_NAME,
        utils::CREATE_VERSION
    );
    let client = reqwest::blocking::Client::builder()
        .user_agent(user_agent)
        .build()
        .unwrap();
    let mut url = format!("{URL_CRATES_API}?user_id={user_id}&per_page={page_size}");
    let mut crates = vec![];
    loop {
        let resp: CratesResponse = client.get(url).send().unwrap().json().unwrap();
        crates.extend(resp.crates);
        match resp.meta.next_page {
            Some(next) => url = format!("{URL_CRATES_API}{next}"),
            None => break,
        }
    }
    crates
}

struct CrateMD {
    name: String,
    repository: String,
    name_md: String,
    badge_md: String,
    url_md: String,
    version_md: String,
    description_md: String,
}

pub fn get_markdown_report(crates: Vec<Crate>) -> String {
    const NAME_TITLE: &str = " Name";
    const VERSION_TITLE: &str = " Version";
    const DESCRIPTION_TITLE: &str = "Description";
    let report = String::new();
    // Prepare unique repository names sorted by name
    let mut repositories: BTreeMap<String, Vec<Crate>> = BTreeMap::new();
    for c in crates {
        let repository = c.repository.clone();
        if repository.starts_with(GITHUB_PREFIX) {
            let suffix = repository.trim_start_matches(GITHUB_PREFIX);
            let gh_account_name = suffix
                .split("/")
                .next()
                .expect("failed to extract GitHub account name from repository name");
            let key = format!("{GITHUB_PREFIX}{gh_account_name}");
            repositories
                .entry(key)
                .and_modify(|v| v.push(c.clone()))
                .or_insert(vec![c]);
        } else {
            println!("WARNING: Repository is not on GiHub: {}", repository);
        }
    }
    println!("# Crates");
    for key in repositories.keys() {
        println!("\n## {}\n", key);
        let mut crates_md = vec![];
        if let Some(mut crates) = repositories.get(key).cloned() {
            crates.sort_by_key(|c| c.name.clone());
            let mut name_width = NAME_TITLE.len();
            let mut version_width = VERSION_TITLE.len();
            let mut description_width = DESCRIPTION_TITLE.len();
            for c in crates {
                let name_md = format!("[{}]", c.name.replace("-", "\u{2011}"));
                let badge_md = format!("[{}-badge]", c.name);
                let url_md = format!("[{}-url]", c.name);
                let version_md = format!("[!{}{}]{}", name_md, badge_md, url_md);
                let description_md = c.description.replace("|", "\\|");
                let crate_md = CrateMD {
                    name: c.name,
                    repository: c.repository,
                    name_md,
                    badge_md,
                    url_md,
                    version_md,
                    description_md,
                };
                if crate_md.name_md.len() > name_width {
                    name_width = crate_md.name_md.len();
                }
                if crate_md.version_md.len() > version_width {
                    version_width = crate_md.version_md.len();
                }
                if crate_md.description_md.len() > description_width {
                    description_width = crate_md.description_md.len();
                }
                crates_md.push(crate_md);
            }
            let name_column_width = name_width + 2;
            let version_column_width = version_width + 2;
            let description_column_width = description_width + 2;
            println!(
                "|{:name_column_width$}|{:version_column_width$}|{:description_column_width$}|",
                NAME_TITLE, VERSION_TITLE, DESCRIPTION_TITLE
            );
            println!(
                "|{}|{}|{}|",
                "-".repeat(name_column_width),
                "-".repeat(version_column_width),
                "-".repeat(description_column_width)
            );
            for c_md in &crates_md {
                println!(
                    "| {:name_width$} | {:version_width$} | {:description_width$} |",
                    c_md.name_md, c_md.version_md, c_md.description_md
                );
            }
            println!();
            for c_md in crates_md {
                println!("{}: {}", c_md.name_md, c_md.repository);
                println!("{}: {URL_SHIELDS_CRATES}{}.svg", c_md.badge_md, c_md.name);
                println!("{}: {URL_CRATES}{}", c_md.url_md, c_md.name);
                println!();
            }
        }
    }
    report
}

#[test]
fn a() {
    let c = Crate {
        name: "sedi".to_string(),
        max_version: "0.2.0".to_string(),
        description: "Inplace stream editor".to_string(),
        repository: "https://github.com/EngosSoftware/sedi.git".to_string(),
    };
    println!("{}", get_markdown_report(vec![c]));
}
