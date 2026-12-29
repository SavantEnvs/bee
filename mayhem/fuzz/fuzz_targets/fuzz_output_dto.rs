// JSON -> OutputDto -> Output (basic/alias/foundry/NFT/treasury outputs as sent to the REST API).
#![no_main]

use bee_block::{output::{dto::OutputDto, Output}, protocol::ProtocolParameters};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(dto) = serde_json::from_slice::<OutputDto>(data) else {
        return Corpus::Reject;
    };
    // black_box keeps the optimizer from dropping a call whose result is unused.
    let _ = core::hint::black_box(Output::try_from_dto(&dto, ProtocolParameters::default().token_supply()));
    Corpus::Keep
});
