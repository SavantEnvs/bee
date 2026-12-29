// JSON -> PayloadDto -> Payload (transaction, milestone, tagged data, treasury payloads).
#![no_main]

use bee_block::{payload::{dto::PayloadDto, Payload}, protocol::ProtocolParameters};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(dto) = serde_json::from_slice::<PayloadDto>(data) else {
        return Corpus::Reject;
    };
    // black_box keeps the optimizer from dropping a call whose result is unused.
    let _ = core::hint::black_box(Payload::try_from_dto(&dto, &ProtocolParameters::default()));
    Corpus::Keep
});
