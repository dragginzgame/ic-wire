use super::*;
use wire::evolution::{RecoveryContext, decode_projected};

fn read_state<const FUTURE: bool>(
    state: OpaqueOpen<'_>,
    ctx: &RecoveryContext<'_>,
) -> Result<Option<u8>, WireError> {
    ctx.required_open(state, |id, field| match id {
        1 => field.decode::<()>().map(|()| Some(0)),
        3 if FUTURE => field.decode::<u8>().map(Some),
        _ => Ok(None),
    })
}

#[derive(Debug, PartialEq, Eq)]
enum Projection<'a> {
    Absent,
    Retained {
        first: Option<u8>,
        nested: Option<u8>,
        witness: &'a str,
    },
}

fn decode<const FUTURE: bool>(bytes: &[u8]) -> Result<(Projection<'_>, &str), WireError> {
    decode_projected(
        bytes,
        Encoding::Payload,
        LIMITS,
        |root: Projected<'_, Packet<'_, FUTURE>>, ctx| {
            root.extensions.visit(ctx, |_, _| Ok(()))?;
            let packet = root.core;
            let projection = ctx.child().nested(|scope| {
                packet.scope.project(scope, |body: Body<'_>, scope| {
                    let first = scope.nested(|scope| {
                        let mut first = None;
                        for (index, item) in body.items.into_vec().into_iter().enumerate() {
                            let actual = scope.nested(|scope| read_state::<FUTURE>(item, scope))?;
                            if index == 0 {
                                first = actual;
                            }
                        }
                        Ok(first)
                    })?;
                    let nested = scope
                        .nested(|scope| {
                            body.nested
                                .project(scope.read_context(), read_state::<FUTURE>)
                        })?
                        .flatten();
                    Ok(Projection::Retained {
                        first,
                        nested,
                        witness: body.witness.as_str(),
                    })
                })
            })?;
            Ok((
                projection.unwrap_or(Projection::Absent),
                packet.tail.as_str(),
            ))
        },
    )
}

pub(crate) fn check(dir: &Path) -> Result<(), Box<dyn Error>> {
    for (case, name) in Witness::CASES {
        let bytes = std::fs::read(dir.join(format!("recover-{name}-js.bin")))?;
        let expected = match case {
            Witness::Known => Projection::Retained {
                first: Some(0),
                nested: Some(0),
                witness: "after Δ",
            },
            Witness::FutureInner => Projection::Retained {
                first: Some(0),
                nested: None,
                witness: "after Δ",
            },
            Witness::FutureOuter | Witness::Absent => Projection::Absent,
        };
        assert_eq!(decode::<false>(&bytes)?, (expected, "outside"));
        let expected = match case {
            Witness::Known => Projection::Retained {
                first: Some(0),
                nested: Some(0),
                witness: "after Δ",
            },
            Witness::FutureInner => Projection::Retained {
                first: Some(0),
                nested: Some(42),
                witness: "after Δ",
            },
            Witness::FutureOuter => Projection::Retained {
                first: Some(42),
                nested: Some(0),
                witness: "after Δ",
            },
            Witness::Absent => Projection::Absent,
        };
        assert_eq!(decode::<true>(&bytes)?, (expected, "outside"));
    }
    let bad = std::fs::read(dir.join("recover-malformed-js.bin"))?;
    assert_eq!(decode::<false>(&bad), Err(WireError::Malformed));
    Ok(())
}
