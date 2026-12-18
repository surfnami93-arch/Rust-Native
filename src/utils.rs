use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

#[derive(Serialize, Deserialize, Debug)]
pub struct JsonSystem {
    pub history: Vec<String>,
    pub variables: std::collections::HashMap<String, String>,
}

impl JsonSystem {
    pub fn save_state(state: &Self) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(state).unwrap();
        fs::write("state.json", json)
    }
    pub fn load_state() -> Self {
        match fs::read_to_string("state.json") {
            Ok(content) => serde_json::from_str(&content).unwrap_or_else(|_| Self {
                history: Vec::new(),
                variables: std::collections::HashMap::new(),
            }),
            Err(_) => Self {
                history: Vec::new(),
                variables: std::collections::HashMap::new(),
            },
        }
    }
}

pub fn dir() -> PathBuf {
    match env::current_dir() {
        Ok(path) => path,                             // 成功: PathBuf を取り出して返す
        Err(e) => panic!("current_dir error: {}", e), // 失敗: panic
    }
}

use std::io::{Error, ErrorKind};
pub fn cargo_search_command() -> std::io::Result<std::path::PathBuf> {
    let cmd_name = "cargo"; // 最初の要素だけ取り出す(消費される)
    let path = std::env::var("PATH")
        .unwrap_or_default()
        .split(';')
        .find_map(|dir| {
            let candidate = std::path::Path::new(dir)
                .join(cmd_name)
                .with_extension("exe");
            candidate.exists().then_some(candidate)
        });

    match path {
        Some(p) => {
            return Ok(p);
        }
        None => println!("cargo not install"),
    }
    return Err(Error::new(
        ErrorKind::NotFound,
        "Please install Cargo.
                Since Rust Native is built on Cargo, it won't work without Cargo."
            .to_string(),
    ));
}

pub fn search_command(cmd_name: &str) -> std::io::Result<std::path::PathBuf> {
    let path = std::env::var("PATH")
        .unwrap_or_default()
        .split(';')
        .find_map(|dir| {
            let candidate = std::path::Path::new(dir)
                .join(cmd_name)
                .with_extension("exe");
            candidate.exists().then_some(candidate)
        });

    match path {
        Some(p) => {
            return Ok(p);
        }
        None => println!("cargo not install"),
    }
    return Err(Error::new(
        ErrorKind::NotFound,
        "Please install Cargo.
                Since Rust Native is built on Cargo, it won't work without Cargo."
            .to_string(),
    ));
}
pub fn excuting_exe(path: &std::path::Path, arguments: Vec<String>) {
    Command::new(path)
        .args(arguments)
        .status()
        .expect("起動できませんでした");
}

pub fn input(value: &str) -> String {
    let mut input = String::new();

    print!("{value}");
    io::stdout().flush().unwrap(); // ← これを追加

    io::stdin().read_line(&mut input).expect("入力エラー");

    input.trim().to_string()
}

pub fn is_dir_empty(path: PathBuf) -> std::io::Result<bool> {
    Ok(fs::read_dir(path)?.next().is_none())
}
