//! Generated client exchange for nested inline records and tuple tails.
use std::{collections::BTreeMap, error::Error, path::Path};

use wire::{
    List, Wire,
    evolution::{__private::EvolvingSchema, Method},
    typescript::{PayloadLimits, SchemaRegistry},
};

use crate::fixture::LIMITS;

#[derive(Debug, PartialEq, Eq, Wire)]
#[wire(crate = "wire")]
struct PointV1(u16, bool);

#[derive(Debug, PartialEq, Eq, Wire)]
#[wire(crate = "wire")]
struct PointV2(u16, bool, #[wire(id = 3)] Option<()>);

#[derive(Debug, PartialEq, Eq, Wire)]
#[wire(crate = "wire")]
struct JobV1 {
    id: u32,
    point: PointV1,
}

#[derive(Debug, PartialEq, Eq, Wire)]
#[wire(crate = "wire")]
struct JobV2 {
    id: u32,
    point: PointV2,
    #[wire(id = 3)]
    running: Option<bool>,
}

#[derive(Debug, PartialEq, Eq, Wire)]
#[wire(crate = "wire")]
struct Request<Job> {
    jobs: List<Job, 2>,
    cursor: u32,
    #[wire(id = 1)]
    sample: Option<Job>,
}

#[derive(Debug, PartialEq, Eq, Wire)]
#[wire(crate = "wire")]
struct SummaryV1 {
    found: bool,
}

#[derive(Debug, PartialEq, Eq, Wire)]
#[wire(crate = "wire")]
struct SummaryV2 {
    found: bool,
    #[wire(id = 7, required)]
    count: u16,
}

#[derive(Debug, PartialEq, Eq, Wire)]
#[wire(crate = "wire")]
struct Reply<Summary> {
    result: Result<Option<Summary>, u16>,
    cursor: u32,
}

const V1: Method<Request<JobV1>, Reply<SummaryV1>> = Method::new("scan_jobs", LIMITS, LIMITS);
const V2: Method<Request<JobV2>, Reply<SummaryV2>> = Method::new("scan_jobs", LIMITS, LIMITS);

fn request_v1() -> Request<JobV1> {
    Request {
        jobs: List::new(vec![JobV1 {
            id: 7,
            point: PointV1(19, true),
        }])
        .unwrap(),
        cursor: 42,
        sample: None,
    }
}

fn request_v2() -> Request<JobV2> {
    Request {
        jobs: List::new(vec![JobV2 {
            id: 7,
            point: PointV2(19, true, Some(())),
            running: Some(false),
        }])
        .unwrap(),
        cursor: 42,
        sample: Some(JobV2 {
            id: 12,
            point: PointV2(31, false, None),
            running: Some(true),
        }),
    }
}

fn reply_v1() -> Reply<SummaryV1> {
    Reply {
        result: Ok(Some(SummaryV1 { found: true })),
        cursor: 42,
    }
}

fn reply_v2() -> Reply<SummaryV2> {
    Reply {
        result: Ok(Some(SummaryV2 {
            found: true,
            count: 11,
        })),
        cursor: 42,
    }
}

fn write_client<T: EvolvingSchema, R: EvolvingSchema>(
    method: &Method<T, R>,
    destination: &Path,
) -> Result<(), Box<dyn Error>> {
    let limits = PayloadLimits {
        bytes: 128,
        nodes: 512,
        depth: 24,
    };
    let mut registry = SchemaRegistry::new(Default::default()).map_err(|err| format!("{err:?}"))?;
    let codec = registry
        .register_evolving_method(method, "scanJobs", ("Request", limits), ("Reply", limits))
        .map_err(|err| format!("{err:?}"))?;
    let graph = registry.finish().map_err(|err| format!("{err:?}"))?;
    let source = graph
        .method_module(&[codec], "./runtime.ts", &BTreeMap::new(), |report| {
            assert!(report.is_clean(), "{report:?}");
        })
        .map_err(|err| format!("{err:?}"))?;
    std::fs::write(destination, source)?;
    Ok(())
}

pub(super) fn emit(directory: &Path) -> Result<(), Box<dyn Error>> {
    write_client(&V1, &directory.join("nested-v1.ts"))?;
    write_client(&V2, &directory.join("nested-v2.ts"))?;

    let mut bytes = Vec::new();
    V1.encode_request(&request_v1(), &mut bytes)?;
    std::fs::write(directory.join("nested-v1-request.bin"), &bytes)?;
    V2.encode_request(&request_v2(), &mut bytes)?;
    std::fs::write(directory.join("nested-v2-request.bin"), &bytes)?;
    V1.encode_reply(&reply_v1(), &mut bytes)?;
    std::fs::write(directory.join("nested-v1-reply.bin"), &bytes)?;
    V2.encode_reply(&reply_v2(), &mut bytes)?;
    std::fs::write(directory.join("nested-v2-reply.bin"), &bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) use tests::check_clients;
