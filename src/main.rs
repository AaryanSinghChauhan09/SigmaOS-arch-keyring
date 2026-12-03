// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Pacman Keyring CLI

use pacman_keyring::{GpgKey, KeyStatus, Keyring};
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    Keyring::state_path()
}

fn load() -> Keyring {
    let path = state_path();
    if path.exists() {
        if let Ok(k) = Keyring::load_from(&path) {
            return k;
        }
    }
    Keyring::new()
}

fn save(k: &Keyring) -> Result<(), String> {
    k.save_to(&state_path())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-pacman-keyring <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <id> <fingerprint> <name> <email> <status>");
    eprintln!("  remove <id>");
    eprintln!("  list");
    eprintln!("  list-valid");
    eprintln!("  list-revoked");
    eprintln!("  path");
    exit(2);
}

fn parse_key_status(s: &str) -> KeyStatus {
    match s.to_lowercase().as_str() {
        "unknown" => KeyStatus::Unknown,
        "revoked" => KeyStatus::Revoked,
        "expired" => KeyStatus::Expired,
        "valid" => KeyStatus::Valid,
        _ => KeyStatus::Unknown,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut keyring = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 6 {
                    return Err("usage: sigmaos-pacman-keyring add <id> <fingerprint> <name> <email> <status>".into());
                }
                let key = GpgKey {
                    id: args[1].clone(),
                    fingerprint: args[2].clone(),
                    name: args[3].clone(),
                    email: args[4].clone(),
                    status: parse_key_status(&args[5]),
                    created: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                    expires: None,
                };
                keyring.add_key(key).map_err(|e| e.to_string())?;
                save(&keyring)?;
                println!("added key '{}'", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-pacman-keyring remove <id>".into());
                }
                keyring.remove_key(&args[1]).map_err(|e| e.to_string())?;
                save(&keyring)?;
                println!("removed key '{}'", args[1]);
            }
            "list" => {
                for k in keyring.list_keys() {
                    println!("{} — {} — {} — {:?}", k.id, k.name, k.email, k.status);
                }
                println!("count: {}", keyring.key_count());
            }
            "list-valid" => {
                for k in keyring.list_valid_keys() {
                    println!("{} — {} — {}", k.id, k.name, k.email);
                }
            }
            "list-revoked" => {
                for k in keyring.list_revoked_keys() {
                    println!("{} — {} — {}", k.id, k.name, k.email);
                }
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-pacman-keyring: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
