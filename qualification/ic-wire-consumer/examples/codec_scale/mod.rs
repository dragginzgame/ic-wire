//! Codec-only guest. The host owns the contents of the exchange buffer between calls.
use std::cell::RefCell;

thread_local! { static BUFFER: RefCell<[u8; 256]> = const { RefCell::new([0; 256]) }; }

/// Address of the input/output area for this single-threaded Wasm guest.
#[expect(unsafe_code, reason = "Host needs the guest exchange buffer address")]
#[unsafe(no_mangle)]
pub extern "C" fn buffer() -> *mut u8 {
    BUFFER.with_borrow_mut(|b| b.as_mut_ptr())
}

// Both shapes have identical Postcard bytes. Nested adds a named header,
// a row record and a closed enum around the same values.
#[cfg(not(feature = "codec-scale-nested"))]
macro_rules! dto {
    ($revision:ty, $id:ty, $value:ty) => {
        #[derive(serde::Deserialize, serde::Serialize)]
        struct Dto {
            revision: u32,
            label: String,
            rows: Vec<(u32, Option<u32>)>,
        }
        impl Dto {
            #[cfg(feature = "codec-scale-encode")]
            fn sample(n: u32) -> Self {
                Self {
                    revision: n,
                    label: String::from("row"),
                    rows: vec![(n, Some(n))],
                }
            }
            #[cfg(not(feature = "codec-scale-encode"))]
            fn observed(&self) -> u32 {
                self.revision
                    ^ self.label.len() as u32
                    ^ self
                        .rows
                        .iter()
                        .fold(0, |sum, (id, value)| sum + id + value.unwrap_or(0))
            }
        }
    };
}

#[cfg(feature = "codec-scale-nested")]
macro_rules! dto {
    ($revision:ty, $id:ty, $value:ty) => {
        #[derive(serde::Deserialize, serde::Serialize)]
        struct Header {
            revision: $revision,
            label: String,
        }
        #[derive(serde::Deserialize, serde::Serialize)]
        enum Value {
            Absent,
            Present($value),
        }
        #[derive(serde::Deserialize, serde::Serialize)]
        struct Row {
            id: $id,
            value: Value,
        }
        #[derive(serde::Deserialize, serde::Serialize)]
        struct Dto {
            header: Header,
            rows: Vec<Row>,
        }
        impl Dto {
            #[cfg(feature = "codec-scale-encode")]
            fn sample(n: u32) -> Self {
                Self {
                    header: Header {
                        revision: n as _,
                        label: String::from("row"),
                    },
                    rows: vec![Row {
                        id: n as _,
                        value: Value::Present(n as _),
                    }],
                }
            }
            #[cfg(not(feature = "codec-scale-encode"))]
            fn observed(&self) -> u32 {
                self.header.revision as u32
                    ^ self.header.label.len() as u32
                    ^ self.rows.iter().fold(0, |sum, row| {
                        sum + row.id as u32
                            + match row.value {
                                Value::Absent => 0,
                                Value::Present(n) => n as u32,
                            }
                    })
            }
        }
    };
}

#[cfg(not(feature = "codec-scale-distinct"))]
dto!(u32, u32, u32);

macro_rules! endpoint {
    ($name:ident, $revision:ty, $id:ty, $value:ty) => {
        mod $name {
            use crate::BUFFER;
            #[cfg(not(feature = "codec-scale-distinct"))]
            use crate::Dto;
            use wire::{Direction, Encoding, Limits};
            #[cfg(all(feature = "codec-scale-distinct", not(feature = "codec-scale-varied")))]
            dto!(u32, u32, u32);
            #[cfg(feature = "codec-scale-varied")]
            dto!($revision, $id, $value);
            const ID: u64 = wire::method_id(stringify!($name));

            #[expect(
                unsafe_code,
                reason = "Each measured method has its own reachable Wasm export"
            )]
            #[unsafe(export_name = stringify!($name))]
            extern "C" fn run(input: u32, nodes: usize) -> i32 {
                let limits = Limits {
                    bytes: 256,
                    allocation: 4096,
                    nodes,
                    depth: 16,
                };
                #[cfg(feature = "codec-scale-encode")]
                {
                    let frame = Encoding::Frame {
                        method: ID,
                        direction: Direction::Response,
                    };
                    match wire::evolution::encode_closed_core(&Dto::sample(input), frame, limits) {
                        Ok(bytes) => BUFFER.with_borrow_mut(|b| {
                            b[..bytes.len()].copy_from_slice(&bytes);
                            bytes.len() as i32
                        }),
                        Err(_) => -1,
                    }
                }
                #[cfg(not(feature = "codec-scale-encode"))]
                BUFFER.with_borrow(|b| {
                    let Some(bytes) = b.get(..input as usize) else {
                        return -1;
                    };
                    let frame = Encoding::Frame {
                        method: ID,
                        direction: Direction::Request,
                    };
                    wire::evolution::decode_projected(bytes, frame, limits, |record, context| {
                        record
                            .extensions
                            .visit(context, |_, _| Err(wire::Error::Trailing))?;
                        let value: Dto = record.core;
                        Ok(value.observed() as i32)
                    })
                    .unwrap_or(-1)
                })
            }
        }
    };
}
endpoint!(m00, u32, u32, u32);
#[cfg(feature = "codec-scale-many")]
mod more {
    // Vary the header, row ID and enum payload widths independently.
    macro_rules! group {
        ($id:ty, $value:ty; $a:ident, $b:ident, $c:ident) => {
            endpoint!($a, u32, $id, $value);
            endpoint!($b, u16, $id, $value);
            endpoint!($c, u64, $id, $value);
        };
    }
    group!(u32, u32; m01, m02, m03);
    group!(u16, u32; m04, m05, m06);
    group!(u64, u32; m07, m08, m09);
    group!(u32, u16; m10, m11, m12);
    group!(u16, u16; m13, m14, m15);
    group!(u64, u16; m16, m17, m18);
    group!(u32, u64; m19, m20, m21);
    group!(u16, u64; m22, m23, m24);
    group!(u64, u64; m25, m26, m27);
    group!(u32, u32; m28, m29, m30);
    group!(u16, u32; m31, m32, m33);
    group!(u64, u32; m34, m35, m36);
    group!(u32, u16; m37, m38, m39);
    group!(u16, u16; m40, m41, m42);
    group!(u64, u16; m43, m44, m45);
}
