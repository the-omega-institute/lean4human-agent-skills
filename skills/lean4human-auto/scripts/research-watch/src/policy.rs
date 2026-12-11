#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (eligible && !already_dispatched)
))]
pub fn should_dispatch(eligible: bool, already_dispatched: bool) -> bool {
    eligible && !already_dispatched
}
