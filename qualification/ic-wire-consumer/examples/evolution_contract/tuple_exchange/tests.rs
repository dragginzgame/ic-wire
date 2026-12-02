use super::*;
use wire::evolution::decode_projected;

fn decode_a(bytes: &[u8], direction: Direction) -> Result<(), WireError> {
    decode_projected(
        bytes,
        frame(direction),
        LIMITS,
        |packet: Projected<'_, (List<RowA<'_>, 4>, u64)>, ctx| {
            let (list, sequence) = packet.core;
            assert_eq!(sequence, SEQUENCE);
            Empty::decode_extensions(ExtensionSlot::from_raw(packet.extensions), ctx)?;
            ctx.child().nested(|rows| {
                let [first, second] = list.into_vec().try_into().ok().unwrap();
                for (row, expected) in [(first, (777, "first")), (second, (9, "second"))] {
                    rows.nested(|row_ctx| {
                        assert_eq!((row.0, row.1.as_str()), expected);
                        Empty::decode_extensions(row.2, row_ctx)?;
                        Ok(())
                    })?;
                }
                Ok(())
            })
        },
    )
}

fn decode_b(bytes: &[u8], direction: Direction, extended: bool) -> Result<(), WireError> {
    decode_projected(
        bytes,
        frame(direction),
        LIMITS,
        |packet: Projected<'_, (List<RowB<'_>, 4>, u64)>, ctx| {
            let (list, sequence) = packet.core;
            assert_eq!(sequence, SEQUENCE);
            let tail =
                PacketTail::decode_extensions(ExtensionSlot::from_raw(packet.extensions), ctx)?;
            assert_eq!(tail.flag, extended.then_some(false));
            ctx.child().nested(|rows| {
                let [first, second] = list.into_vec().try_into().ok().unwrap();
                for (row, expected, tail) in [
                    (first, (777, "first"), (extended.then_some("extra Δ"), None)),
                    (second, (9, "second"), (None, extended.then_some(()))),
                ] {
                    rows.nested(|row_ctx| {
                        assert_eq!((row.0, row.1.as_str()), expected);
                        let decoded = RowTail::decode_extensions(row.2, row_ctx)?;
                        assert_eq!(
                            (decoded.note.map(|text| text.as_str()), decoded.marker),
                            tail
                        );
                        Ok(())
                    })?;
                }
                Ok(())
            })
        },
    )
}

pub(crate) fn check(dir: &Path) -> Result<(), Box<dyn Error>> {
    for (suffix, direction) in [("req", Direction::Request), ("res", Direction::Response)] {
        for (revision, extended) in [("a", false), ("b", true)] {
            let name = format!("tuple-{revision}-{suffix}");
            let rust = std::fs::read(dir.join(format!("{name}.bin")))?;
            let browser = std::fs::read(dir.join(format!("{name}-js.bin")))?;
            assert_eq!(rust, browser);
            decode_a(&browser, direction)?;
            decode_b(&browser, direction, extended)?;
            for end in 0..browser.len() {
                assert!(decode_a(&browser[..end], direction).is_err());
                assert!(decode_b(&browser[..end], direction, extended).is_err());
            }
        }
    }
    let invalid = std::fs::read(dir.join("tuple-invalid-slot-js.bin"))?;
    assert_eq!(
        decode_b(&invalid, Direction::Response, true),
        Err(WireError::Malformed)
    );
    decode_a(&invalid, Direction::Response)?;
    Ok(())
}
