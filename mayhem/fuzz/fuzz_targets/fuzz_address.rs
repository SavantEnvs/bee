// Copyright 2020-2021 IOTA Stiftung
// SPDX-License-Identifier: Apache-2.0

#![no_main]

use bee_block::address::Address;

use libfuzzer_sys::fuzz_target;
use packable::PackableExt;

fuzz_target!(|data: &[u8]| {
    // black_box keeps the optimizer from dropping a call whose result is unused.
    let _ = core::hint::black_box(Address::unpack_verified(data, &()));
});
