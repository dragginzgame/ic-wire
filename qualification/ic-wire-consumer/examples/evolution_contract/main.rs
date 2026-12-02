//! Bidirectional generated-client qualification for the sparse extension design.
#[cfg_attr(
    not(test),
    allow(dead_code, reason = "The generator only writes fixtures")
)]
mod fixture;
mod inline_exchange;
mod nested_inline_exchange;
mod recovery_exchange;
mod schema;
mod tuple_exchange;

use std::{collections::BTreeMap, error::Error, path::Path};
use wire::typescript::{Method, PayloadLimits, RUNTIME};

fn generate<const REV: u8>(directory: &Path, name: &str) -> Result<(), Box<dyn Error>> {
    let graph = schema::graph::<REV>().map_err(|error| format!("{error:?}"))?;
    let limits = PayloadLimits {
        bytes: (fixture::LIMITS.bytes - 11) as u64,
        nodes: fixture::LIMITS.nodes as u64,
        depth: fixture::LIMITS.depth as u64,
    };
    let method = Method {
        export: "packet",
        id: fixture::METHOD,
        request: "Batch",
        response: "Batch",
        request_limits: limits,
        response_limits: limits,
    };
    let mut reports = Vec::new();
    let source = graph
        .method_module(&[method], "./runtime.ts", &BTreeMap::new(), |report| {
            reports.push(report)
        })
        .map_err(|error| format!("{error:?}"))?;
    assert!(
        reports.iter().all(|report| report.is_clean()),
        "{reports:?}"
    );
    std::fs::write(directory.join(format!("{name}.ts")), source)?;
    let manifests = graph
        .api_manifests(&[(method.export, method)])
        .map_err(|error| format!("{error:?}"))?;
    std::fs::write(
        directory.join(format!("{name}.json")),
        &manifests[method.export],
    )?;
    let mut frame = Vec::new();
    fixture::encode::<REV>(4, fixture::LIMITS, &mut frame)?;
    std::fs::write(directory.join(format!("{name}.bin")), frame)?;
    Ok(())
}

fn emit(directory: &Path) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(directory)?;
    std::fs::write(directory.join("package.json"), r#"{"type":"module"}"#)?;
    std::fs::write(directory.join("runtime.ts"), RUNTIME)?;
    std::fs::write(directory.join("exchange.mjs"), include_str!("exchange.mjs"))?;
    generate::<0>(directory, "a")?;
    generate::<1>(directory, "b")?;
    generate::<2>(directory, "c")?;
    recovery_exchange::emit(directory)?;
    tuple_exchange::emit(directory)?;
    inline_exchange::emit(directory)?;
    nested_inline_exchange::emit(directory)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let directory = arguments.next().ok_or("expected output directory")?;
    if arguments.next().is_some() {
        return Err("expected exactly one output directory".into());
    }
    emit(Path::new(&directory))
}

#[cfg(test)]
mod tests;
