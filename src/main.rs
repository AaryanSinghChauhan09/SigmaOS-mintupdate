//! CLI entrypoint for `sigmaos-mintupdate`.
//!
//! Commands:
//! - `check --updates-file PATH [policy flags] [--json]` — run one update
//!   check through the policy engine using the JSON file backend.
//! - `policy show [--json]` — print the effective default policy.
//!
//! The tool never touches a package system; it only classifies and decides.

#![forbid(unsafe_code)]

use sigmaos_mintupdate_lib::{Channel, FileBackend, MintUpdateError, UpdateEngine, UpdatePolicy};
use std::process::ExitCode;

fn print_help() {
    println!(
        "sigmaos_mintupdate 0.1.0 — update policy engine\n\
         Usage:\n  \
           sigmaos-mintupdate check --updates-file PATH [--json] [policy flags]\n  \
           sigmaos-mintupdate policy show [--json]\n\
         Policy flags (check):\n  \
           --channel stable|current      release track (default: stable)\n  \
           --auto-security on|off        auto-apply security updates (default: on)\n  \
           --auto-minor on|off           auto-apply bugfix/feature updates (default: off)\n  \
           --hold PKG [--hold PKG]...    pin a package (always Hold)"
    );
}

fn parse_on_off(raw: &str) -> Result<bool, MintUpdateError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "1" | "yes" => Ok(true),
        "off" | "false" | "0" | "no" => Ok(false),
        other => Err(MintUpdateError::InvalidItem(format!(
            "expected on|off, got '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return ExitCode::SUCCESS;
    }

    let mut updates_file: Option<String> = None;
    let mut json = false;
    let mut policy = UpdatePolicy::default();
    let mut i = 1usize; // skip command word handled below
    let command = args[0].as_str();

    while i < args.len() {
        let flag = args[i].as_str();
        let take_value = |i: &mut usize| -> Result<String, MintUpdateError> {
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| MintUpdateError::InvalidItem(format!("{flag} requires a value")))
        };
        match flag {
            "--updates-file" => match take_value(&mut i) {
                Ok(v) => updates_file = Some(v),
                Err(e) => {
                    eprintln!("sigmaos_mintupdate: {e}");
                    return ExitCode::from(2);
                }
            },
            "--channel" => match take_value(&mut i).and_then(|v| Channel::parse(&v)) {
                Ok(c) => policy.channel = c,
                Err(e) => {
                    eprintln!("sigmaos_mintupdate: {e}");
                    return ExitCode::from(2);
                }
            },
            "--auto-security" => match take_value(&mut i).and_then(|v| parse_on_off(&v)) {
                Ok(b) => policy.auto_security = b,
                Err(e) => {
                    eprintln!("sigmaos_mintupdate: {e}");
                    return ExitCode::from(2);
                }
            },
            "--auto-minor" => match take_value(&mut i).and_then(|v| parse_on_off(&v)) {
                Ok(b) => policy.auto_minor = b,
                Err(e) => {
                    eprintln!("sigmaos_mintupdate: {e}");
                    return ExitCode::from(2);
                }
            },
            "--hold" => match take_value(&mut i) {
                Ok(v) => {
                    policy.held.insert(v);
                }
                Err(e) => {
                    eprintln!("sigmaos_mintupdate: {e}");
                    return ExitCode::from(2);
                }
            },
            "--json" => json = true,
            // `policy show` — the only positional token accepted.
            "show" if command == "policy" => {}
            other => {
                eprintln!("sigmaos_mintupdate: unknown flag '{other}'");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    match command {
        "policy" => {
            if json {
                match serde_json::to_string(&policy) {
                    Ok(s) => println!("{s}"),
                    Err(e) => {
                        eprintln!("sigmaos_mintupdate: {e}");
                        return ExitCode::from(1);
                    }
                }
            } else {
                println!("channel:        {}", policy.channel.as_str());
                println!("auto-security:  {}", policy.auto_security);
                println!("auto-minor:     {}", policy.auto_minor);
                println!("held:           {}", policy.held.len());
                for name in &policy.held {
                    println!("  hold {name}");
                }
            }
            ExitCode::SUCCESS
        }
        "check" => {
            let Some(path) = updates_file else {
                eprintln!("sigmaos_mintupdate: check requires --updates-file PATH");
                return ExitCode::from(2);
            };
            let backend = FileBackend::new(&path);
            let engine = UpdateEngine::with_policy(backend, policy);
            match engine.check() {
                Ok(report) => {
                    if json {
                        match serde_json::to_string(&report) {
                            Ok(s) => println!("{s}"),
                            Err(e) => {
                                eprintln!("sigmaos_mintupdate: {e}");
                                return ExitCode::from(1);
                            }
                        }
                    } else {
                        for ri in &report.items {
                            println!(
                                "{}\t{}\t{} -> {}\t{}",
                                ri.decision.as_str(),
                                ri.item.name,
                                ri.item.from_version,
                                ri.item.to_version,
                                ri.item.class.as_str()
                            );
                        }
                        let (a, n, h) = report.decision_counts();
                        println!("apply={a} notify={n} hold={h}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos_mintupdate: {e}");
                    ExitCode::from(1)
                }
            }
        }
        other => {
            eprintln!("sigmaos_mintupdate: unknown command '{other}'");
            print_help();
            ExitCode::from(2)
        }
    }
}
