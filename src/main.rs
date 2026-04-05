use clap::Parser;
use crossterm::event::{read, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub enum TargetKind {
    File,
    Directory,
}

pub struct TargetRule {
    pub name: &'static str,
    pub kind: TargetKind,
    pub requires_parent_contains: Option<&'static str>,
    pub requires_child_contains: Option<&'static str>,
}

impl TargetRule {
    fn matches(&self, path: &Path, is_dir: bool) -> bool {
        match self.kind {
            TargetKind::File if is_dir => return false,
            TargetKind::Directory if !is_dir => return false,
            _ => {}
        }

        if path.file_name().and_then(|n| n.to_str()) != Some(self.name) {
            return false;
        }

        if let Some(parent_req) = self.requires_parent_contains {
            if let Some(parent) = path.parent() {
                if !parent.join(parent_req).exists() {
                    return false;
                }
            } else {
                return false;
            }
        }

        if let Some(child_req) = self.requires_child_contains {
            if !path.join(child_req).exists() {
                return false;
            }
        }

        true
    }
}



fn clean_directory(dir: &Path, auto_confirm: bool, verbose: bool, prune: bool, rules: &[TargetRule]) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            if verbose {
                eprintln!("Skipping directory {} (access error: {})", dir.display(), e);
            }
            return; // アクセス権限がない場合などはスキップ
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let is_dir = path.is_dir();

        let mut should_delete = false;
        for rule in rules {
            if rule.matches(&path, is_dir) {
                should_delete = true;
                break;
            }
        }

        if should_delete {
            let confirmed = if auto_confirm {
                println!("Deleting: {}", path.display());
                true
            } else {
                let kind_str = if is_dir { "Directory" } else { "File" };
                print!("Delete {} {}? [Y/n]: ", kind_str, path.display());
                let _ = io::stdout().flush();

                let _ = terminal::enable_raw_mode();
                // バッファに残った入力を捨てる
                while crossterm::event::poll(std::time::Duration::ZERO).unwrap_or(false) {
                    let _ = read();
                }
                let result = loop {
                    match read() {
                        Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => match key.code {
                            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                                break true;
                            }
                            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                break false;
                            }
                            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                                let _ = terminal::disable_raw_mode();
                                println!();
                                std::process::exit(130);
                            }
                            _ => {} // 未知のキーは無視して待ち続ける
                        },
                        _ => {} // キー以外のイベント（フォーカス変化など）は無視
                    }
                };
                let _ = terminal::disable_raw_mode();

                if result {
                    println!("Deleting");
                } else {
                    println!("Skipped");
                }
                result
            };

            if confirmed {
                let res = if is_dir {
                    fs::remove_dir_all(&path)
                } else {
                    fs::remove_file(&path)
                };

                if let Err(e) = res {
                    eprintln!("Failed to delete {}: {}", path.display(), e);
                }
                continue; // 削除したので再帰しない
            } else {
                if prune {
                    continue; // サブツリーをスキップ（デフォルト）
                }
                // --no-prune の場合はフォールスルーして再帰
            }
        }

        // 削除対象でなければ、ディレクトリの場合のみ再帰的に探索
        if is_dir {
            clean_directory(&path, auto_confirm, verbose, prune, rules);
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about = "A cleaner utility to remove cache and build directories.", long_about = None)]
struct Args {
    /// Skip confirmation prompts and automatically delete targets
    #[arg(short = 'y', long = "yes")]
    yes: bool,

    /// Show verbose output (e.g., access denied errors)
    #[arg(short = 'v', long = "verbose")]
    verbose: bool,

    /// Recurse into skipped directories instead of pruning their subtrees
    #[arg(long = "no-prune")]
    no_prune: bool,

    /// The root directory to start cleaning from
    #[arg(default_value = ".")]
    path: PathBuf,
}

mod rules;

fn main() {
    let args = Args::parse();

    println!("Starting cleanup from: {}", args.path.display());
    clean_directory(&args.path, args.yes, args.verbose, !args.no_prune, rules::DEFAULT_RULES);
    println!("Done.");
}
