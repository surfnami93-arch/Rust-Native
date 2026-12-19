use semver::Version;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::process::Command;
mod build;
mod new;
mod utils;
use build::Build;
mod convert;
use crate::utils::excuting_exe;
use crate::utils::input;
use new::New;

const LICENCE: &str = r#"MIT License

Copyright (c) [2026] [surfnami-arch]

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."#;

const HELP: &str = r#"run:                                そのプログラムをビルドして実行します。
build:                              そのプログラムをビルドします。
release:                            そのプログラムを高度なレベルでビルドします。
init:                               そのプロジェクトを初期化します。
new [project name]:                 指定のプロジェクト名のプロジェクトフォルダを作成します。
-v or -version or --v or --version: バージョンを表示します。
licence or -licence:                ライセンスを表示します。
-help or help:                      ヘルプを表示します。
rollback                            GitHub側のデータを使ってプロジェクトを上書きします
deploy                              GitHub側のデータを上書きします
connect                             GitHub側とつなぎます
delete [project_name]               プロジェクトを削除します
_ [cargo_command]                   Cargoのコマンドを実行します
"#;

fn main() {
    let mut state = crate::utils::JsonSystem::load_state();
    if !state.variables.contains_key("legacy_start") {
        state
            .variables
            .insert("legacy_start".to_string(), "true".to_string());
        let _ = crate::utils::JsonSystem::save_state(&state);
        println!("\n     Welcome to Rust Native! Type help for a list of commands.\n");
        println!(
            "HomePage: https://rustnative.porikun.net  Doc: https://rustnative.porikun.net/doc GitHub: https://github.com/surfnami93-arch/Rust-Native"
        );
    }
    let cmds: Vec<String> = env::args().collect();
    let path = utils::dir();
    match cmds.get(1).map(|s| s.as_str()) {
        Some("new") => {
            match check(&cmds) {
                Some(r) => {
                    if path.join(r).exists() {
                        println!("{r}は既に存在します");
                        return;
                    }
                    New::new(&path, r)
                }
                None => panic!("プロジェクト名を指定してください"),
            }
            return;
        }
        Some("-version") | Some("-v") | Some("--version") | Some("--v") => {
            println!("v0.1.0");
            return;
        }
        Some("-licence") | Some("licence") => {
            println!("{LICENCE}");
            return;
        }
        Some("-help") | Some("help") => {
            println!("{HELP}");
            return;
        }
        Some("delete") => {
            if input("Are you really sure about this?(Ok/No): ") == "No" {
                return;
            }
            let project_path = crate::utils::dir().join("test");
            match cmds.get(2) {
                Some(a) => {
                    if OsStr::new(a) == project_path.file_name().unwrap() {
                        remove_all(project_path.as_path()).unwrap();
                    } else {
                        println!("The entered project name differs from the actual project name.");
                        return;
                    }
                }
                None => {
                    println!("引数が指定されていません");
                    return;
                }
            }
            return;
        }
        None => {
            println!("{HELP}");
            return;
        }
        Some(_) => {}
    }
    if !(path.join("Rustn.toml").exists()) {
        println!("“Rustn.toml” does not exist");
        return;
    }
    match cmds.get(1).map(|s| s.as_str()) {
        Some("run") | Some("r") => match Build::build(&path.as_path(), "r") {
            Ok(()) => {}
            Err(e) => println!("Err: {e}"),
        },
        Some("build") | Some("b") => match Build::build(&path.as_path(), "b") {
            Ok(()) => println!("Finish OK!"),
            Err(e) => println!("Err: {e}"),
        },
        Some("init") => New::init(&path),
        Some("release") => match Build::build(&path.as_path(), "re") {
            Ok(()) => println!("Release OK!"),
            Err(e) => println!("Err: {e}"),
        },
        Some("connect") => {
            connect();
        }
        Some("rollback") => {
            rollback();
        }
        Some("deploy") => {
            deploy();
        }
        Some(_) => {
            let project_name = path.file_name().unwrap();
            let cargo_pass = path.join("target").join("cargo").join(&project_name);
            if !(cargo_pass.exists()) {
                println!(
                    "target/cargo/{}が存在しません, 一度コンパイルしてから実行してください",
                    project_name.display()
                );
                return;
            }
            let args = match cmds.get(1..) {
                Some(s) if !s.is_empty() => s.to_vec(),
                _ => vec![String::new()],
            };
            Command::new(crate::utils::cargo_search_command().unwrap())
                .args(&args)
                .current_dir(&cargo_pass)
                .status()
                .unwrap();
            if args.first().map(|s| s.as_str()) == Some("add") {
                back_cargo();
            }
        }
        None => {}
    }
}
fn check(cmds: &[String]) -> Option<&str> {
    match cmds.get(2).map(|s| s.as_str()) {
        Some(p) => Some(p),
        None => None,
    }
}

fn connect() {
    let git_path = crate::utils::search_command("git").unwrap();
    let link = input(
        "・Set up a remote repository
    After setting up a repository on GitHub, please enter the link
    https://github.com/
    link: ",
    );
    excuting_exe(&git_path, vec!["init".to_string()]);
    excuting_exe(
        &git_path,
        vec![
            "remote".to_string(),
            "add".to_string(),
            "origin".to_string(),
            link,
        ],
    );
    println!("OK!");
}
fn deploy() {
    let git_path = crate::utils::search_command("git").unwrap();
    let path = crate::utils::dir();
    if !(path.join(".git").exists()) {
        println!("I haven't connected it to a GitHub project yet.");
        return;
    }
    let is_dir_empty =
        match crate::utils::is_dir_empty(path.join(".git").join("refs").join("heads")) {
            Ok(e) => e,
            Err(_) => {
                panic!("gitのアップデートによるエラーが発生しました。 対応までお待ちください")
            }
        };
    if is_dir_empty {
        let mut version = input(
                    "Please enter the version when committing to GitHub(If the input is empty, the value will be 0.1.0): ",
                );
        let content = r#"
/target
state.json
"#;
        fs::write(path.join(".gitignore"), content).unwrap();
        if version.trim().is_empty() {
            version = "0.1.0".to_string();
        }
        excuting_exe(&git_path, vec!["add".to_string(), ".".to_string()]);
        excuting_exe(
            &git_path,
            vec![
                "commit".to_string(),
                "-m".to_string(),
                "Initial commit".to_string(),
            ],
        );
        excuting_exe(
            &git_path,
            vec![
                "tag".to_string(),
                "-a".to_string(),
                version.clone(),
                "-m".to_string(),
                version.clone(),
            ],
        );
        excuting_exe(
            &git_path,
            vec!["branch".to_string(), "-M".to_string(), "main".to_string()],
        );
        excuting_exe(&git_path, vec!["fetch".to_string(), "origin".to_string()]);
        excuting_exe(
            &git_path,
            vec![
                "push".to_string(),
                "-u".to_string(),
                "origin".to_string(),
                "main".to_string(),
                "--follow-tags".to_string(),
                "--force-with-lease".to_string(),
            ],
        );
    } else {
        // GitHub Push
        let ver = input(
            "Please enter the version when committing to GitHub (Press Enter to auto-fill): ",
        );
        let version: String;
        // input() は既に trim 済みなので、空かどうかだけを見れば足りる
        if ver.is_empty() {
            let output = Command::new(&git_path)
                .arg("tag")
                .arg("--sort=-version:refname")
                .output()
                .expect("tag取得中にエラーが発生しました");
            // git tag は全タグを改行区切りで返す(新しい順)。
            // バージョンとして読める最初のタグ(= 最新)を探す。
            let stdout = String::from_utf8_lossy(&output.stdout);
            let latest = stdout
                .lines()
                .map(|l| l.trim().trim_start_matches('v'))
                .find_map(|l| Version::parse(l).ok());

            match latest {
                Some(mut v) => {
                    v.patch += 1;
                    version = v.to_string();
                }
                None => {
                    println!("Since no version number is specified on GitHub, it will be 0.1.0.");
                    version = "0.1.0".to_string();
                }
            }
        } else {
            version = ver;
        }
        let mut com = input("Enter a comment for your GitHub commit: ");
        if com.trim().is_empty() {
            com = format!("release {}", version);
        }
        excuting_exe(&git_path, vec!["add".to_string(), ".".to_string()]);
        excuting_exe(&git_path, vec!["commit".to_string(), "-m".to_string(), com]);
        excuting_exe(
            &git_path,
            vec![
                "tag".to_string(),
                "-a".to_string(),
                version.clone(),
                "-m".to_string(),
                version.clone(),
            ],
        );
        excuting_exe(
            &git_path,
            vec!["push".to_string(), "--follow-tags".to_string()],
        );
    }
}
fn rollback() {
    if input("Are you really sure about this?(Ok/No): ") == "No" {
        return;
    }
    let git_path = crate::utils::search_command("git").unwrap();
    excuting_exe(&git_path, vec!["fetch".to_string(), "origin".to_string()]);
    excuting_exe(
        &git_path,
        vec![
            "reset".to_string(),
            "--hard".to_string(),
            "origin/main".to_string(),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_convert_rs() {
        let text = r#"f main
    p("Hello World");
"#;
        dbg!(crate::convert::ConvertRs::convert_rs(text));
    }
    #[test]
    fn test_build() {
        match Build::build(utils::dir().as_path(), "b") {
            Ok(()) => println!("Building OK!"),
            Err(e) => println!("Err: {e}"),
        };
    }
}

use std::io;
use std::path::Path;

fn remove_all(path: &Path) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            clear_readonly(path)?;
            fs::remove_dir_all(path)
        }
        other => other,
    }
}

fn clear_readonly(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        return Ok(()); // シンボリックリンクの先は触らない
    }
    let mut perm = meta.permissions();
    perm.set_readonly(false);
    fs::set_permissions(path, perm)?;

    if meta.is_dir() {
        for entry in fs::read_dir(path)? {
            clear_readonly(&entry?.path())?;
        }
    }
    Ok(())
}

fn back_cargo() {
    let path = utils::dir();
    let project_name = path.file_name().unwrap();
    let cargo_toml = path
        .join("target")
        .join("cargo")
        .join(project_name)
        .join("Cargo.toml");
    let rustn_toml = path.join("Rustn.toml");
    let read = fs::read_to_string(cargo_toml).unwrap();
    let trans_read = convert::ConvertCargoToml::convert_cargo_toml(read.as_str());
    fs::write(rustn_toml, trans_read).unwrap();
}
