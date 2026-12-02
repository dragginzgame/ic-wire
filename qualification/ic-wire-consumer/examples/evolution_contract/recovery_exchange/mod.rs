//! Generated-client exchange for recovery above a required variant.
use std::{collections::BTreeMap, error::Error, path::Path};

use serde::{Deserialize, Serialize};
use wire::{
    Encoding, Error as WireError, List, TextRef,
    evolution::{OpaqueOpen, Projected, Recoverable, WriteContext, encode_projected_into},
    typescript::{GenerationError, PayloadLimits, SchemaContext, SchemaRegistry, Wire},
};

use wire::typescript::__private::{Value, json};

use crate::fixture::LIMITS;

#[derive(Serialize, Deserialize)]
struct Packet<'a, const FUTURE: bool> {
    #[serde(borrow)]
    scope: Recoverable<'a>,
    #[serde(borrow)]
    tail: TextRef<'a, 16>,
}

#[derive(Serialize, Deserialize)]
struct Body<'a> {
    #[serde(borrow)]
    items: List<OpaqueOpen<'a>, 4>,
    #[serde(borrow)]
    nested: Recoverable<'a>,
    #[serde(borrow)]
    witness: TextRef<'a, 16>,
}

fn state_schema<const FUTURE: bool>(ctx: &mut SchemaContext) -> Result<Value, GenerationError> {
    let mut cases = vec![json!({"id":1,"name":"Idle","value":ctx.describe::<()>()?})];
    if FUTURE {
        cases.push(json!({"id":3,"name":"Active","value":ctx.describe::<u8>()?}));
    }
    Ok(json!({"k":"open-variant","required":true,"variants":cases}))
}

impl<const FUTURE: bool> Wire for Packet<'_, FUTURE> {
    fn schema(ctx: &mut SchemaContext) -> Result<Value, GenerationError> {
        let state = state_schema::<FUTURE>(ctx)?;
        let text = ctx.describe::<TextRef<'_, 16>>()?;
        Ok(json!({"k":"extension-record","fields":[
            {"name":"scope","value":{"k":"recover","item":{"k":"record","fields":[
                {"name":"items","value":{"k":"list","max":4,"item":state}},
                {"name":"nested","value":{"k":"recover","item":state}},
                {"name":"witness","value":text}
            ]}}},
            {"name":"tail","value":text}
        ],"extensions":[]}))
    }
}

#[derive(Clone, Copy)]
enum Witness {
    Known,
    FutureInner,
    FutureOuter,
    Absent,
}

impl Witness {
    const CASES: [(Self, &'static str); 4] = [
        (Self::Known, "known"),
        (Self::FutureInner, "future-inner"),
        (Self::FutureOuter, "future-outer"),
        (Self::Absent, "absent"),
    ];
}

fn selected<'a>(
    ctx: &WriteContext<'_>,
    future: bool,
    scratch: &'a mut [u8],
) -> Result<OpaqueOpen<'a>, WireError> {
    if future {
        OpaqueOpen::write(ctx, 3, &42_u8, scratch)
    } else {
        OpaqueOpen::unit(1)
    }
}

fn encode(case: Witness) -> Result<Vec<u8>, WireError> {
    let mut output = Vec::new();
    let mut scope_bytes = [0; 40];
    let mut item = [0; 1];
    let mut state_bytes = [0; 1];
    let mut nested_bytes = [0; 3];
    encode_projected_into(&mut output, Encoding::Payload, LIMITS, |ctx| {
        let scope = ctx.child().nested(|scope| {
            if matches!(case, Witness::Absent) {
                return Ok(Recoverable::absent());
            }
            let body = scope.nested(|body| {
                let items = body.nested(|items| {
                    let state = items.nested(|element| {
                        selected(element, matches!(case, Witness::FutureOuter), &mut item)
                    })?;
                    List::new(vec![state, OpaqueOpen::unit(1)?])
                })?;
                let nested = body.nested(|nested| {
                    let state = nested.nested(|state| {
                        selected(
                            state,
                            matches!(case, Witness::FutureInner),
                            &mut state_bytes,
                        )
                    })?;
                    Recoverable::write(nested, &state, &mut nested_bytes)
                })?;
                Ok::<_, WireError>(Body {
                    items,
                    nested,
                    witness: TextRef::new("after Δ")?,
                })
            })?;
            Recoverable::write(scope, &body, &mut scope_bytes)
        })?;
        Ok(Projected::empty(Packet::<true> {
            scope,
            tail: TextRef::new("outside")?,
        }))
    })?;
    Ok(output)
}

fn emit_codec<const FUTURE: bool>(dir: &Path, name: &str) -> Result<(), Box<dyn Error>> {
    let mut registry = SchemaRegistry::new(Default::default()).map_err(|e| format!("{e:?}"))?;
    registry
        .register::<Packet<'_, FUTURE>>("RecoveryPacket")
        .map_err(|e| format!("{e:?}"))?;
    let graph = registry.finish().map_err(|e| format!("{e:?}"))?;
    let source = graph
        .payload_module(
            "packet",
            "RecoveryPacket",
            "./runtime.ts",
            PayloadLimits {
                bytes: 128,
                nodes: 256,
                depth: 20,
            },
            &BTreeMap::new(),
            |report| assert!(report.is_clean(), "{report:?}"),
        )
        .map_err(|e| format!("{e:?}"))?;
    std::fs::write(dir.join(name), source)?;
    Ok(())
}

pub(super) fn emit(dir: &Path) -> Result<(), Box<dyn Error>> {
    emit_codec::<false>(dir, "recover-a.ts")?;
    emit_codec::<true>(dir, "recover-b.ts")?;
    for (case, name) in Witness::CASES {
        std::fs::write(dir.join(format!("recover-{name}.bin")), encode(case)?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(super) use tests::check;
