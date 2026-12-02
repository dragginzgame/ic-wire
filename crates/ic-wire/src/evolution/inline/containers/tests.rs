use super::{Inline, Prepared};
use crate::{Encoding, Error, LimitKind, Limits, List, evolution::inline};
use alloc::{boxed::Box, vec, vec::Vec};

const LIMITS: Limits = Limits {
    bytes: 64,
    allocation: 8 * 1024,
    nodes: 256,
    depth: 24,
};

#[test]
fn standard_containers_preserve_their_serde_bytes() {
    type Rows = List<Option<Result<[u16; 2], u32>>, 4>;
    let rows = Rows::new(vec![Some(Ok([500, 12])), None, Some(Err(99))]).unwrap();
    let mut output = Vec::new();
    inline::tests::encode_inline(&rows, &mut output, Encoding::Payload, LIMITS, &mut []).unwrap();

    assert_eq!(output, [3, 1, 0, 244, 3, 12, 0, 1, 1, 99]);
    assert_eq!(
        inline::decode_inline::<Rows>(&output, Encoding::Payload, LIMITS),
        Ok(rows)
    );

    let text = Box::<str>::from("row");
    inline::tests::encode_inline(&text, &mut output, Encoding::Payload, LIMITS, &mut []).unwrap();
    assert_eq!(output, [3, b'r', b'o', b'w']);
    assert_eq!(
        inline::decode_inline::<Box<str>>(&output, Encoding::Payload, LIMITS),
        Ok(text)
    );
}

#[derive(Debug, PartialEq, Eq)]
struct Checked(u8);

impl<'de> Inline<'de> for Checked {
    type Encoded<'s> = u8;
    type Decoded = u8;

    fn prepare<'s>(
        &'s self,
        _: &crate::evolution::WriteContext<'_>,
        scratch: &'s mut [u8],
    ) -> Prepared<'s, Self::Encoded<'s>> {
        Ok((self.0, scratch))
    }

    fn project(input: Self::Decoded, _: &crate::evolution::ReadContext<'_>) -> Result<Self, Error> {
        match input {
            0 => Err(Error::Incompatible),
            1 => Err(Error::Malformed),
            value => Ok(Self(value)),
        }
    }
}

#[test]
fn collection_incompatibility_still_checks_later_elements() {
    assert_eq!(
        inline::decode_inline::<List<Checked, 2>>(&[2, 0, 1], Encoding::Payload, LIMITS),
        Err(Error::Malformed)
    );
    assert_eq!(
        inline::decode_inline::<Vec<Checked>>(&[2, 0, 2], Encoding::Payload, LIMITS),
        Err(Error::Incompatible)
    );
    assert_eq!(
        inline::decode_inline::<[Checked; 2]>(&[0, 1], Encoding::Payload, LIMITS),
        Err(Error::Malformed)
    );
}

#[test]
fn staging_allocations_are_admitted_before_serializing() {
    let mut output = vec![255];
    let limits = Limits {
        allocation: LIMITS.bytes,
        ..LIMITS
    };
    assert_eq!(
        inline::tests::encode_inline(
            &vec![8_u16; 2],
            &mut output,
            Encoding::Payload,
            limits,
            &mut []
        ),
        Err(Error::Limit(LimitKind::Allocation))
    );
    assert!(output.is_empty());
}
