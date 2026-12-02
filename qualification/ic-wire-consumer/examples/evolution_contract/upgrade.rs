//! Offline checks for chronological API manifest baselines.
#![forbid(unsafe_code)]

mod compatibility;
#[allow(
    dead_code,
    reason = "Only the fixture declarations are needed to export manifests"
)]
mod fixture;
mod manifest_check;
#[allow(
    dead_code,
    reason = "The upgrade fixture can select request and response independently"
)]
mod schema;

use compatibility::Compatibility;
use manifest_check::Service;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};
use wire::typescript::{Method, PayloadLimits, SchemaRegistry, Wire};

const USAGE: &str = "Usage: evolution-upgrade check BASELINE_DIR [BASELINE_DIR ...] CANDIDATE_DIR\n       evolution-upgrade fixture A|B|C OUTPUT_DIR\n\nList supported baselines in chronological order. Each directory contains per-method API manifests and modes.json. Add an optional retired.json sidecar for stable extension tombstones.";

fn method_manifest<Request: Wire, Response: Wire>() -> Result<String, String> {
    let mut registry =
        SchemaRegistry::new(Default::default()).map_err(|error| format!("{error:?}"))?;
    registry
        .register::<Request>("Request")
        .map_err(|error| format!("{error:?}"))?;
    registry
        .register::<Response>("Reply")
        .map_err(|error| format!("{error:?}"))?;
    let registry = registry.finish().map_err(|error| format!("{error:?}"))?;
    let limits = PayloadLimits {
        bytes: (fixture::LIMITS.bytes - 11) as u64,
        nodes: fixture::LIMITS.nodes as u64,
        depth: fixture::LIMITS.depth as u64,
    };
    let method = Method {
        export: "packet",
        id: fixture::METHOD,
        request: "Request",
        response: "Reply",
        request_limits: limits,
        response_limits: limits,
    };
    let mut manifests = registry
        .api_manifests(&[("packet", method)])
        .map_err(|error| format!("{error:?}"))?;
    manifests
        .remove("packet")
        .ok_or_else(|| "missing packet manifest".into())
}

fn fixture_manifest<const REQUEST: u8, const RESPONSE: u8>() -> Result<String, String> {
    use fixture::{Batch, Row};

    method_manifest::<Batch<'_, Row<'_, REQUEST>>, Batch<'_, Row<'_, RESPONSE>>>()
}

fn write_fixture(revision: &str, directory: &Path) -> Result<(), String> {
    let manifest = match revision {
        "A" => fixture_manifest::<0, 0>(),
        "B" => fixture_manifest::<1, 1>(),
        "C" => fixture_manifest::<2, 2>(),
        _ => return Err("expected fixture revision A, B or C".into()),
    }?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    for (name, contents) in [
        ("packet.json", manifest.as_str()),
        ("modes.json", "{\"packet\":\"update\"}\n"),
    ] {
        let path = directory.join(name);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .and_then(|mut file| file.write_all(contents.as_bytes()))
            .map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(())
}

fn run() -> Result<ExitCode, String> {
    let mut args = std::env::args_os().skip(1);
    match args.next().as_deref().and_then(|value| value.to_str()) {
        Some("check") => {
            let mut paths: Vec<_> = args.map(PathBuf::from).collect();
            let path = paths.pop().ok_or(USAGE)?;
            if paths.is_empty() {
                return Err(USAGE.into());
            }
            if paths.len() > manifest_check::MAX_HISTORY {
                return Err("too many baseline directories".into());
            }
            let history = paths
                .iter()
                .map(|path| Service::load(path))
                .collect::<Result<Vec<_>, _>>()?;
            let current = Service::load(&path)?;
            match manifest_check::check(&history, &current)? {
                Compatibility::Preserved => println!("Compatible. Declared values are preserved."),
                Compatibility::Drops(paths) => {
                    println!("Compatible with data dropped at these paths.");
                    for path in paths {
                        println!("  {path}");
                    }
                }
                Compatibility::Breaking { path, reason } => {
                    eprintln!("Breaking at {path}. {reason}.");
                    return Ok(ExitCode::FAILURE);
                }
                Compatibility::Unsupported { path, reason } => {
                    return Err(format!("Cannot check {path}. {reason}."));
                }
            }
        }
        Some("fixture") => {
            let revision = args
                .next()
                .and_then(|value| value.into_string().ok())
                .ok_or(USAGE)?;
            let directory = args.next().ok_or(USAGE)?;
            if args.next().is_some() {
                return Err(USAGE.into());
            }
            write_fixture(&revision, Path::new(&directory))?;
        }
        Some("--help" | "-h") => println!("{USAGE}"),
        _ => return Err(USAGE.into()),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod upgrade_tests;
