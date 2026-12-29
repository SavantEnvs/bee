// REST API request body: JSON -> BlockDto -> Block (the path `POST /api/core/v2/blocks` takes).
#![no_main]

use bee_block::{protocol::ProtocolParameters, Block, BlockDto};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    let Ok(dto) = serde_json::from_slice::<BlockDto>(data) else {
        return Corpus::Reject;
    };
    // black_box keeps the optimizer from dropping a call whose result is unused.
    let _ = core::hint::black_box(Block::try_from_dto(&dto, &ProtocolParameters::default()));
    Corpus::Keep
});
