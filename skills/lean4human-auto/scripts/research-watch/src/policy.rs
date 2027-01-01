#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (!duplicate && named && !placeholder)
))]
pub fn disclosed_family(duplicate: bool, named: bool, placeholder: bool) -> bool {
    !duplicate && named && !placeholder
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (day + 1 < today)
))]
pub fn expired_log(day: u64, today: u64) -> bool {
    day < today && today - day > 1
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (ready && review && !in_flight && !replayed)
))]
pub fn may_claim(ready: bool, review: bool, in_flight: bool, replayed: bool) -> bool {
    ready && review && !in_flight && !replayed
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (same_delivery && !pending_claim && valid_transition)
))]
pub fn may_transition(same_delivery: bool, pending_claim: bool, valid_transition: bool) -> bool {
    same_delivery && !pending_claim && valid_transition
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
    ensures result == (session && !personal && subject && slug && key)
))]
pub fn catalog_options(
    session: bool,
    personal: bool,
    subject: bool,
    slug: bool,
    key: bool,
) -> bool {
    session && !personal && subject && slug && key
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (stored_key == is_key)
))]
pub fn selected_login(stored_key: bool, is_key: bool) -> bool {
    stored_key == is_key
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (session_route && same_owner && proxy_only && restricted && single_match)
))]
pub fn agent_access(
    session_route: bool,
    same_owner: bool,
    proxy_only: bool,
    restricted: bool,
    single_match: bool,
) -> bool {
    session_route && same_owner && proxy_only && restricted && single_match
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (same_slug && valid_service && matches_connection)
))]
pub fn advertised_service(same_slug: bool, valid_service: bool, matches_connection: bool) -> bool {
    same_slug && valid_service && matches_connection
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (same_subject && same_service)
))]
pub fn verified_route(same_subject: bool, same_service: bool) -> bool {
    same_subject && same_service
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (session && same_subject)
))]
pub fn authorized_session(session: bool, same_subject: bool) -> bool {
    session && same_subject
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (version == 2 && same_session)
))]
pub fn matches_dispatch(version: u64, same_session: bool) -> bool {
    version == 2 && same_session
}

#[cfg_attr(
    not(verus_keep_ghost),
    derive(
        serde::Serialize,
        serde::Deserialize,
        Clone,
        Copy,
        Debug,
        PartialEq,
        Eq
    )
)]
#[cfg_attr(not(verus_keep_ghost), serde(rename_all = "snake_case"))]
pub enum AccessFailure {
    Unauthorized,
    Forbidden,
    InvalidResponse,
    Transport,
    Unknown,
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures
        (result == AccessFailure::Unauthorized) == unauthorized,
        (result == AccessFailure::Forbidden) == (!unauthorized && forbidden),
        (result == AccessFailure::InvalidResponse) == (!unauthorized && !forbidden && invalid_response),
        (result == AccessFailure::Transport) == (!unauthorized && !forbidden && !invalid_response && isolated_cli_error && transport),
        (result == AccessFailure::Unknown) == (!unauthorized && !forbidden && !invalid_response && !(isolated_cli_error && transport))
))]
pub fn access_failure(
    unauthorized: bool,
    forbidden: bool,
    invalid_response: bool,
    isolated_cli_error: bool,
    transport: bool,
) -> AccessFailure {
    if unauthorized {
        AccessFailure::Unauthorized
    } else if forbidden {
        AccessFailure::Forbidden
    } else if invalid_response {
        AccessFailure::InvalidResponse
    } else if isolated_cli_error && transport {
        AccessFailure::Transport
    } else {
        AccessFailure::Unknown
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(seconds =>
    ensures seconds == (if !reconnect || failure != AccessFailure::Transport || retries >= 3 {
        0u64
    } else if retries == 0 { 2u64 } else if retries == 1 { 4u64 } else { 8u64 })
))]
pub fn access_backoff(reconnect: bool, failure: AccessFailure, retries: u8) -> u64 {
    if !reconnect || !matches!(failure, AccessFailure::Transport) {
        return 0;
    }
    match retries {
        0 => 2,
        1 => 4,
        2 => 8,
        _ => 0,
    }
}

pub enum Ack {
    AlreadySeen,
    ClaimPending,
    Record,
    Reject,
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures (result == Ack::AlreadySeen) == seen,
            (result == Ack::ClaimPending) == (!seen && claimed),
            (result == Ack::Record) == (!seen && !claimed && matches_pending),
            (result == Ack::Reject) == (!seen && !claimed && !matches_pending)
))]
pub fn acknowledgment(seen: bool, claimed: bool, matches_pending: bool) -> Ack {
    if seen {
        Ack::AlreadySeen
    } else if claimed {
        Ack::ClaimPending
    } else if matches_pending {
        Ack::Record
    } else {
        Ack::Reject
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (if i == 8 || i == 13 || i == 18 || i == 23 {
        b == 45
    } else if i == 14 {
        b == 52
    } else if i == 19 {
        (56 <= b && b <= 57) || (97 <= b && b <= 98)
    } else {
        (48 <= b && b <= 57) || (97 <= b && b <= 102)
    })
))]
pub fn uuid_v4_byte(i: usize, b: u8) -> bool {
    // ASCII hyphens, version 4, variant 8/9/a/b and lowercase hex digits.
    match i {
        8 | 13 | 18 | 23 => b == 45,
        14 => b == 52,
        19 => b == 56 || b == 57 || b == 97 || b == 98,
        _ => (48 <= b && b <= 57) || (97 <= b && b <= 102),
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (!matched_write || (same_delivery && !(accepted && received)))
))]
pub fn may_replace_delivery(
    matched_write: bool,
    same_delivery: bool,
    accepted: bool,
    received: bool,
) -> bool {
    !(matched_write && (!same_delivery || (accepted && received)))
}

pub enum ClaimOutcome {
    Empty,
    Assigned,
    Uncertain,
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures
        (result == ClaimOutcome::Empty) == (paper_null && assignment_missing),
        (result == ClaimOutcome::Assigned) == (!(paper_null && assignment_missing) && paper_valid && assignment_valid),
        (result == ClaimOutcome::Uncertain) == (!(paper_null && assignment_missing) && !(paper_valid && assignment_valid))
))]
pub fn claim_outcome(
    paper_null: bool,
    assignment_missing: bool,
    paper_valid: bool,
    assignment_valid: bool,
) -> ClaimOutcome {
    if paper_null && assignment_missing {
        ClaimOutcome::Empty
    } else if paper_valid && assignment_valid {
        ClaimOutcome::Assigned
    } else {
        ClaimOutcome::Uncertain
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (same_request && same_subject && same_service && review && (uncertain == reconciled))
))]
pub fn may_finish_claim(
    same_request: bool,
    same_subject: bool,
    same_service: bool,
    review: bool,
    uncertain: bool,
    reconciled: bool,
) -> bool {
    same_request && same_subject && same_service && review && uncertain == reconciled
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (digits && width > 0 && (width == 1 || !starts_zero))
))]
pub fn valid_version_part(width: usize, digits: bool, starts_zero: bool) -> bool {
    digits && width != 0 && !(width > 1 && starts_zero)
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (valid_owner && !reserved_name && valid_chars)
))]
pub fn valid_release_repo(valid_owner: bool, reserved_name: bool, valid_chars: bool) -> bool {
    valid_owner && !reserved_name && valid_chars
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (published && stable)
))]
pub fn eligible_release(published: bool, stable: bool) -> bool {
    published && stable
}

#[cfg_attr(verus_keep_ghost, verus_spec(result =>
    ensures result == (new[0] > seen[0]
        || (new[0] == seen[0] && new[1] > seen[1])
        || (new[0] == seen[0] && new[1] == seen[1] && new[2] > seen[2]))
))]
pub fn newer_release(new: [u64; 3], seen: [u64; 3]) -> bool {
    if new[0] != seen[0] {
        new[0] > seen[0]
    } else if new[1] != seen[1] {
        new[1] > seen[1]
    } else {
        new[2] > seen[2]
    }
}
