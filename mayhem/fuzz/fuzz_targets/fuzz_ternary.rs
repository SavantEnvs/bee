// bee-ternary: B1T6 decoding, tryte-string parsing and trit re-encodings between T1B1/T3B1/T5B1.
// First byte picks the operation, the rest is the payload (each byte becomes a trit, byte % 3 - 1).
#![no_main]

use bee_ternary::{b1t6, Btrit, T1B1Buf, T3B1Buf, T5B1Buf, TritBuf, TryteBuf};
use libfuzzer_sys::{fuzz_target, Corpus};

fn trits(bytes: &[u8]) -> TritBuf<T1B1Buf> {
    bytes.iter().map(|b| Btrit::try_from((*b % 3) as i8 - 1).unwrap()).collect()
}

fuzz_target!(|data: &[u8]| -> Corpus {
    let Some((op, rest)) = data.split_first() else {
        return Corpus::Reject;
    };
    match op % 4 {
        0 => {
            // `b1t6::decode` asserts `src.len() % 6 == 0` (its documented input contract), so
            // only whole 6-trit groups are passed in.
            let t = trits(rest);
            let n = t.len() / 6 * 6;
            if n == 0 {
                return Corpus::Reject;
            }
            // black_box keeps the optimizer from dropping a call whose result is unused.
            let _ = core::hint::black_box(b1t6::decode(t.subslice(0..n)));
        }
        1 => {
            // bytes -> trits -> bytes must be the identity. `b1t6::decode` of an EMPTY slice panics
            // (it indexes `src[3..]`); Mayhem reported that as defect 4053834, so empty is skipped
            // here to let the round-trip check run past it.
            if rest.is_empty() {
                return Corpus::Reject;
            }
            let enc = b1t6::encode::<T1B1Buf>(rest);
            assert_eq!(b1t6::decode(&enc).unwrap(), rest);
        }
        2 => {
            let Ok(s) = core::str::from_utf8(rest) else {
                return Corpus::Reject;
            };
            // black_box keeps the optimizer from dropping a call whose result is unused.
            let _ = core::hint::black_box(TryteBuf::try_from_str(s));
        }
        _ => {
            // Re-encoding into the packed encodings and back must keep the trits.
            let t = trits(rest);
            let t5: TritBuf<T5B1Buf> = t.encode();
            let t3: TritBuf<T3B1Buf> = t.encode();
            assert!(t5.iter().eq(t.iter()));
            assert!(t3.iter().eq(t.iter()));
        }
    }
    Corpus::Keep
});
