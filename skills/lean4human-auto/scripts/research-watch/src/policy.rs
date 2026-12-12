#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (eligible && !already_dispatched)
))]
pub fn should_dispatch(eligible: bool, already_dispatched: bool) -> bool {
    eligible && !already_dispatched
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (1 <= length && length <= 160 && all_valid)
))]
pub fn valid_id(length: usize, all_valid: bool) -> bool {
    (1 <= length && length <= 160) && all_valid
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == ((48 <= b && b <= 57) || (65 <= b && b <= 90)
        || (97 <= b && b <= 122) || b == 45)
))]
pub fn id_byte(b: u8) -> bool {
    // ASCII digits, uppercase and lowercase letters, and hyphen.
    (48 <= b && b <= 57) || (65 <= b && b <= 90) || (97 <= b && b <= 122) || b == 45
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (!has_tasks && !once && !slug && !service && !subject)
))]
pub fn ack_only(has_tasks: bool, once: bool, slug: bool, service: bool, subject: bool) -> bool {
    !(has_tasks || once || slug || service || subject)
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (same_subject && same_service)
))]
pub fn verified_route(same_subject: bool, same_service: bool) -> bool {
    same_subject && same_service
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (valid && (pending || adjudicating) && !visited)
))]
pub fn review_candidate(valid: bool, pending: bool, adjudicating: bool, visited: bool) -> bool {
    valid && (pending || adjudicating) && !visited
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (unproved && prefixed && valid)
))]
pub fn proof_candidate(unproved: bool, prefixed: bool, valid: bool) -> bool {
    unproved && prefixed && valid
}

pub enum Ack {
    AlreadySeen,
    Record,
    Reject,
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures (result == Ack::AlreadySeen) == seen,
            (result == Ack::Record) == (!seen && matches_pending),
            (result == Ack::Reject) == (!seen && !matches_pending)
))]
pub fn acknowledgment(seen: bool, matches_pending: bool) -> Ack {
    if seen {
        Ack::AlreadySeen
    } else if matches_pending {
        Ack::Record
    } else {
        Ack::Reject
    }
}
