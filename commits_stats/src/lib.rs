use std::collections::HashMap;
use chrono::{DateTime, Datelike};

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut result = HashMap::new();

    for commit in data.members() {
        if let Some(author) = commit["author"]["login"].as_str() {
            *result.entry(author.to_string()).or_insert(0) += 1;
        }
    }

    result
}

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut result = HashMap::new();

    for commit in data.members() {
        if let Some(date) = commit["commit"]["author"]["date"].as_str() {
            if let Ok(date) = DateTime::parse_from_rfc3339(date) {
                let week = date.iso_week();
                let key = format!("{}-W{}", week.year(), week.week());

                *result.entry(key).or_insert(0) += 1;
            }
        }
    }

    result
}