// Gossip packets as bee-protocol's peer handler reads them: a 3-byte TLV header, then the body.
// `packets` is pub(crate) in bee-protocol, so its source files are compiled into this binary
// unchanged (they only need bee-block). Dispatch mirrors `Peer::process_packet`
// (bee-protocol/bee-protocol/src/peer/mod.rs); a block body is then unpacked as the block
// processor does (bee-protocol/bee-protocol/src/block/processor.rs).
#![no_main]
#![allow(dead_code, unused_imports)]

#[path = "../../../bee-protocol/bee-protocol/src/packets/mod.rs"]
mod packets;

use bee_block::{protocol::ProtocolParameters, Block};
use libfuzzer_sys::{fuzz_target, Corpus};
use packable::PackableExt;

use packets::{
    tlv_from_bytes, BlockPacket, BlockRequestPacket, HeaderPacket, HeartbeatPacket, MilestoneRequestPacket, Packet,
    HEADER_SIZE,
};

fuzz_target!(|data: &[u8]| -> Corpus {
    // The peer handler always reads exactly HEADER_SIZE bytes before the header is parsed.
    if data.len() < HEADER_SIZE {
        return Corpus::Reject;
    }
    let (header_bytes, bytes) = data.split_at(HEADER_SIZE);
    let header = HeaderPacket::from_bytes(header_bytes.try_into().unwrap());

    match header.packet_type {
        MilestoneRequestPacket::ID => {
            let _ = core::hint::black_box(tlv_from_bytes::<MilestoneRequestPacket>(&header, bytes));
        }
        BlockPacket::ID => {
            if let Ok(packet) = tlv_from_bytes::<BlockPacket>(&header, bytes) {
                let _ = core::hint::black_box(Block::unpack_strict(&packet.bytes[..], &ProtocolParameters::default()));
            }
        }
        BlockRequestPacket::ID => {
            let _ = core::hint::black_box(tlv_from_bytes::<BlockRequestPacket>(&header, bytes));
        }
        HeartbeatPacket::ID => {
            let _ = core::hint::black_box(tlv_from_bytes::<HeartbeatPacket>(&header, bytes));
        }
        _ => {}
    }
    Corpus::Keep
});
