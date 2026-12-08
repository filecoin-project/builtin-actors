// Copyright 2019-2022 ChainSafe Systems
// SPDX-License-Identifier: Apache-2.0, MIT
use fvm_ipld_encoding::tuple::*;
use fvm_shared::METHOD_CONSTRUCTOR;
use num_derive::FromPrimitive;

use fil_actors_runtime::runtime::{ActorCode, Runtime};
use fil_actors_runtime::{ActorError, SYSTEM_ACTOR_ADDR, actor_dispatch, actor_error};

#[cfg(feature = "fil-actor")]
fil_actors_runtime::wasm_trampoline!(Actor);

/// System actor methods.
#[derive(FromPrimitive)]
#[repr(u64)]
pub enum Method {
    Constructor = METHOD_CONSTRUCTOR,
}

/// The state root's `ActorTypes` links to the builtin actor manifest.
/// See [FIP-0123](https://github.com/filecoin-project/FIPs/blob/master/FIPS/fip-0123.md#actortypes).
#[derive(Default, Deserialize_tuple, Serialize_tuple, Debug, Clone)]
pub struct State {}

/// System actor.
pub struct Actor;

impl Actor {
    /// System actor constructor.
    pub fn constructor(rt: &impl Runtime) -> Result<(), ActorError> {
        rt.validate_immediate_caller_is(std::iter::once(&SYSTEM_ACTOR_ADDR))?;

        rt.create(&State {})
    }
}

impl ActorCode for Actor {
    type Methods = Method;

    fn name() -> &'static str {
        "System"
    }

    actor_dispatch! {
        Constructor => constructor,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use fvm_shared::MethodNum;

    use fil_actors_runtime::SYSTEM_ACTOR_ADDR;
    use fil_actors_runtime::runtime::EMPTY_ARR_CID;
    use fil_actors_runtime::test_utils::{MockRuntime, SYSTEM_ACTOR_CODE_ID};

    use crate::{Actor, Method, State};

    pub fn new_runtime() -> MockRuntime {
        MockRuntime {
            receiver: SYSTEM_ACTOR_ADDR,
            caller: RefCell::new(SYSTEM_ACTOR_ADDR),
            caller_type: RefCell::new(*SYSTEM_ACTOR_CODE_ID),
            ..Default::default()
        }
    }

    #[test]
    fn construct_with_root_id() {
        let rt = new_runtime();
        rt.expect_validate_caller_addr(vec![SYSTEM_ACTOR_ADDR]);
        rt.set_caller(*SYSTEM_ACTOR_CODE_ID, SYSTEM_ACTOR_ADDR);
        rt.call::<Actor>(Method::Constructor as MethodNum, None).unwrap();
        rt.verify();

        assert_eq!(*rt.state.borrow(), Some(EMPTY_ARR_CID));
        let state: State = rt.get_state();
        assert_eq!(fvm_ipld_encoding::to_vec(&state).unwrap(), [0x80]);
    }
}
