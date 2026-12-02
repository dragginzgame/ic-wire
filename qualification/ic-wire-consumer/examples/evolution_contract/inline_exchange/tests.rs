use super::*;
use wire::Error;

#[test]
fn empty_block_is_written_in_version_one_and_new_members_default_to_absence() {
    let mut output = Vec::new();
    METHOD_V1
        .encode_request(
            &RequestV1 {
                post_id: 42,
                filters: filters(),
            },
            &mut output,
        )
        .unwrap();
    assert_eq!(&output[11..], &[42, 2, 1, 4, 0, 9, 0]);
    assert_eq!(
        METHOD_V2.decode_request(&output).unwrap().include_count,
        None
    );
    assert_eq!(
        method_v3().decode_request(&output).unwrap(),
        RequestV3 {
            post_id: 42,
            filters: filters(),
            include_count: None,
            audience: None,
        }
    );

    METHOD_V1
        .encode_reply(&ReplyV1(42, true), &mut output)
        .unwrap();
    assert_eq!(&output[11..], &[42, 1, 0]);
    assert_eq!(
        METHOD_V2.decode_reply(&output).unwrap(),
        ReplyV2(42, true, None)
    );
    assert_eq!(
        method_v3().decode_reply(&output).unwrap(),
        ReplyV3(42, true, None, None)
    );
    assert!(METHOD_V1.decode_request(&output).is_err());
}

#[test]
fn old_readers_skip_new_bodies_but_validate_the_extension_block() {
    let method = method_v3();
    let mut output = Vec::new();
    method
        .encode_reply(&ReplyV3(42, true, Some(false), Some(())), &mut output)
        .unwrap();
    assert_eq!(&output[11..], &[42, 1, 5, 3, 1, 0, 4, 0]);
    assert_eq!(METHOD_V1.decode_reply(&output).unwrap(), ReplyV1(42, true));
    assert_eq!(
        METHOD_V2.decode_reply(&output).unwrap(),
        ReplyV2(42, true, Some(false))
    );
    for end in 0..output.len() {
        assert!(METHOD_V1.decode_reply(&output[..end]).is_err());
        assert!(method.decode_reply(&output[..end]).is_err());
    }
    output[16] = 2;
    assert_eq!(METHOD_V1.decode_reply(&output).unwrap(), ReplyV1(42, true));
    assert_eq!(METHOD_V2.decode_reply(&output), Err(Error::Malformed));
    output[17] = 3;
    assert_eq!(METHOD_V1.decode_reply(&output), Err(Error::Malformed));
    method
        .encode_reply(&ReplyV3(42, true, Some(false), None), &mut output)
        .unwrap();
    assert_eq!(&output[11..], &[42, 1, 3, 3, 1, 0]);
}

pub(crate) fn check_clients(directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    for rev in ["v1", "v2", "v3"] {
        let request = std::fs::read(directory.join(format!("inline-{rev}-request-js.bin")))?;
        let reply = std::fs::read(directory.join(format!("inline-{rev}-reply-js.bin")))?;
        assert_eq!(
            METHOD_V1.decode_request(&request)?,
            RequestV1 {
                post_id: 42,
                filters: filters()
            }
        );
        assert_eq!(METHOD_V1.decode_reply(&reply)?, ReplyV1(42, true));
        let include_count = (rev != "v1").then_some(false);
        assert_eq!(
            METHOD_V2.decode_request(&request)?.include_count,
            include_count
        );
        assert_eq!(
            METHOD_V2.decode_reply(&reply)?,
            ReplyV2(42, true, include_count)
        );
        let latest = method_v3().decode_request(&request)?;
        let audience = latest.audience.map(|text| text.as_str());
        assert_eq!(latest.include_count, include_count);
        assert_eq!(audience, (rev == "v3").then_some("team Δ"));
        if let Some(text) = audience {
            assert!(request.as_ptr_range().contains(&text.as_ptr()));
        }
        assert_eq!(
            method_v3().decode_reply(&reply)?,
            ReplyV3(42, true, include_count, (rev == "v3").then_some(()))
        );
    }
    Ok(())
}
