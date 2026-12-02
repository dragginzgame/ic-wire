use super::*;

pub(crate) fn check_clients(directory: &Path) -> Result<(), Box<dyn Error>> {
    let read = |name| std::fs::read(directory.join(format!("nested-{name}-js.bin")));

    let first = read("v1-request")?;
    assert_eq!(V1.decode_request(&first)?, request_v1());
    let latest = V2.decode_request(&first)?;
    assert_eq!(latest.cursor, 42);
    assert_eq!(latest.sample, None);
    assert_eq!(
        latest.jobs.as_slice(),
        &[JobV2 {
            id: 7,
            point: PointV2(19, true, None),
            running: None
        }]
    );

    let latest = read("v2-request")?;
    assert_eq!(V2.decode_request(&latest)?, request_v2());
    let first = V1.decode_request(&latest)?;
    assert_eq!(first.jobs, request_v1().jobs);
    assert_eq!(first.cursor, 42);
    assert_eq!(
        first.sample,
        Some(JobV1 {
            id: 12,
            point: PointV1(31, false)
        })
    );

    let first = read("v1-reply")?;
    assert_eq!(V1.decode_reply(&first)?, reply_v1());
    assert_eq!(V2.decode_reply(&first), Err(wire::Error::Incompatible));
    let latest = read("v2-reply")?;
    assert_eq!(V1.decode_reply(&latest)?, reply_v1());
    assert_eq!(V2.decode_reply(&latest)?, reply_v2());

    let malformed = read("invalid-known")?;
    assert_eq!(V2.decode_request(&malformed), Err(wire::Error::Malformed));
    assert_eq!(V1.decode_request(&malformed)?.cursor, 42);
    Ok(())
}
