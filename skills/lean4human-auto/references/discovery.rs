//! Decision reference for discovery, public revisions and topic papers.
//! The caller supplies observations from the original edition, account and receipts.
//! A ready match includes the edition, selected locator, disposition, permanent ID
//! and public readback. Reassess the answer for that exact target on resume.
use vstd::prelude::*;

verus! {

pub enum NoteSupport {
    Unknown,
    Obsolete,
    Ready,
}

pub enum Upgrade {
    None,
    Pending,  // Includes a request or approval with an unknown outcome.
    Blocked,  // Refused, closed, stale or conflicting evidence.
    Reported, // The site reports current or merged. Verify the actual topic.
    Verified, // Fork synced and original target and both files rechecked.
}

pub enum PairAction {
    Hold,
    Reconcile,
    Request,
    Recheck,
    Submit,
}

/// Public evidence for this exact question after checking our solution.
/// An intake-only search, changed proof or outdated evidence is SearchDue.
#[derive(Clone, Copy)]
pub enum AnswerSearch {
    SearchDue,
    Inconclusive,
    ProgressOnly,
    NoMatch,
    // Inclusive UTC bounds in the same units. Use the earliest possible time
    // across all other independent answers, excluding copies and partial work.
    Dated { own_latest: i64, other_earliest: i64 },
}

#[derive(Clone, Copy)]
pub struct Priority {
    // Independent solution of the whole source question with a verified date.
    pub own_verified: bool,
    pub search: AnswerSearch,
}

pub open spec fn has_priority(p: Priority) -> bool {
    p.own_verified && match p.search {
        AnswerSearch::Dated { own_latest, other_earliest } => own_latest < other_earliest,
        AnswerSearch::NoMatch | AnswerSearch::ProgressOnly => true,
        _ => false,
    }
}

/// The caller binds dates to the first complete versions, not PR creation.
pub fn solved_first(p: Priority) -> (first: bool)
    ensures first == has_priority(p),
{
    p.own_verified && match p.search {
        AnswerSearch::SearchDue | AnswerSearch::Inconclusive => false,
        AnswerSearch::Dated { own_latest, other_earliest } => own_latest < other_earliest,
        AnswerSearch::NoMatch | AnswerSearch::ProgressOnly => true,
    }
}

/// Eligibility covers scope, rights and topic rules. Own verification covers
/// independent provenance, the exact Lean files and the full source question.
/// Match the original target and the latest verified main at each write.
/// Request permission includes the signed route and a known compatible fix.
pub fn combined_submission(
    priority: Priority,
    eligible: bool, base_matches: bool, existing_submission: bool,
    support: NoteSupport, request_allowed: bool, upgrade: Upgrade,
) -> (action: PairAction)
    ensures
        (action == PairAction::Reconcile) == (existing_submission || upgrade == Upgrade::Pending),
        (action == PairAction::Recheck) == (!existing_submission && eligible
            && upgrade == Upgrade::Reported),
        (action == PairAction::Request) == (!existing_submission && eligible && base_matches
            && has_priority(priority)
            && support == NoteSupport::Obsolete && request_allowed && upgrade == Upgrade::None),
        (action == PairAction::Submit) == (!existing_submission && eligible && base_matches
            && has_priority(priority)
            && support == NoteSupport::Ready && (upgrade == Upgrade::None || upgrade == Upgrade::Verified)),
{
    if existing_submission || matches!(upgrade, Upgrade::Pending) {
        PairAction::Reconcile
    } else if !eligible {
        PairAction::Hold
    } else if matches!(upgrade, Upgrade::Reported) {
        PairAction::Recheck
    } else if !base_matches || matches!(upgrade, Upgrade::Blocked) || !solved_first(priority) {
        PairAction::Hold
    } else {
        match support {
            NoteSupport::Ready => PairAction::Submit,
            NoteSupport::Obsolete if request_allowed && matches!(upgrade, Upgrade::None) =>
                PairAction::Request,
            _ => PairAction::Hold,
        }
    }
}

pub enum Supplement {
    Hold,
    Reconcile,
    Upgrade,
    Submit,
}

/// One manual or idle supplement at a possible public write. Absence requires
/// complete history. Rights cover the note. Upgrade permission also requires
/// a verified official fix and a supported maintenance route. A pending write
/// includes a maintenance PR until its protected merge has been verified.
pub fn supplement(
    priority: Priority, in_scope: bool, own_receipt: bool, absent: bool, rights: bool,
    pending: bool, support: NoteSupport, upgrade_allowed: bool,
) -> (action: Supplement)
    ensures
        (action == Supplement::Reconcile) == pending,
        (action == Supplement::Submit) == (!pending && has_priority(priority) && in_scope && own_receipt
            && absent && rights && support == NoteSupport::Ready),
        (action == Supplement::Upgrade) == (!pending && has_priority(priority) && in_scope && own_receipt
            && absent && rights && support == NoteSupport::Obsolete && upgrade_allowed),
{
    if pending {
        Supplement::Reconcile
    } else if in_scope && own_receipt && absent && rights && solved_first(priority) {
        match support {
            NoteSupport::Ready => Supplement::Submit,
            NoteSupport::Obsolete if upgrade_allowed => Supplement::Upgrade,
            _ => Supplement::Hold,
        }
    } else {
        Supplement::Hold
    }
}

pub enum Selection {
    ResumeRead,
    Skip,
    Prepare,
}

/// For one fixed edition, an eligible parent is the newest public round,
/// still requesting changes and accepting revisions within the run's scope.
/// Only Prepare proceeds to the inventory and authorization checks in next.
pub fn revision_parent(
    complete_history: bool, eligible_parent: bool, active_candidate: bool,
) -> (choice: Selection)
    ensures
        (choice == Selection::ResumeRead) == !complete_history,
        (choice == Selection::Skip) == (complete_history && (!eligible_parent || active_candidate)),
        (choice == Selection::Prepare) == (complete_history && eligible_parent && !active_candidate),
{
    if !complete_history {
        Selection::ResumeRead
    } else if active_candidate || !eligible_parent {
        Selection::Skip
    } else {
        Selection::Prepare
    }
}

pub enum Intent {
    Recommend,
    Submit,
    TrackPublication,
    AttemptProof,
}

pub enum Record {
    Candidate,
    WriteUncertain,
    SourcePending,
    OwnedRound,
}

/// A confirmed match suffices to skip. Only a complete lookup can establish
/// absence. Revision is reserved for a parent selected by revision_parent.
pub enum Paper {
    Listed,
    Unknown,
    Absent,
    Revision,
}

/// Use the same distinct locator IDs from the independent source census
/// for the draft and readback. Check every leaf in source order.
pub fn covers(expected: &[u64], actual: &[u64]) -> (complete: bool)
    ensures complete == (
        expected.len() > 0 && expected.len() == actual.len()
        && (forall|i: int| 0 <= i < expected.len() ==> expected[i] == actual[i])
    ),
{
    if expected.is_empty() || expected.len() != actual.len() {
        return false;
    }
    let mut i = 0;
    while i < expected.len()
        invariant
            i <= expected.len() == actual.len(),
            forall|j: int| 0 <= j < i ==> expected@[j] == actual@[j],
        decreases expected.len() - i,
    {
        if expected[i] != actual[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Failed or incomplete eligibility checks (including admission) give Ineligible.
/// For an existing answer, only the user's request can opt into formalization.
pub enum ProofTarget {
    Ineligible,
    Open,
    Solved { formalization_requested: bool },
}

pub struct Evidence<'a> {
    pub paper: Paper,
    pub eligible_candidate: bool,
    pub verified_account: bool,
    pub expected: &'a [u64],
    pub inventory: &'a [u64],
    pub resolved: bool,
    pub write_in_scope: bool,
    pub public_target_matches: bool,
    pub proof_target: ProofTarget,
}

pub enum Next {
    Search,
    Recommend,
    Hold,
    SubmitInventory,
    ReconcileOriginalWrite,
    ReconcileSource,
    ReturnRound,
    FollowSelectedLocator,
    ReturnPublicTarget,
    StartProof,
}

pub fn next(intent: Intent, record: Record, evidence: Evidence) -> (action: Next)
    ensures
        (action == Next::ReconcileOriginalWrite) == (record == Record::WriteUncertain),
        (action == Next::ReconcileSource) == (record == Record::SourcePending),
        (action == Next::SubmitInventory) == (
            record == Record::Candidate && intent != Intent::Recommend
            && (evidence.paper == Paper::Absent || evidence.paper == Paper::Revision)
            && evidence.eligible_candidate && evidence.verified_account
            && evidence.expected.len() > 0 && evidence.expected.len() == evidence.inventory.len()
            && (forall|i: int| 0 <= i < evidence.expected.len()
                ==> evidence.expected[i] == evidence.inventory[i])
            && evidence.resolved && evidence.write_in_scope
        ),
        intent == Intent::Recommend ==> action != Next::SubmitInventory && action != Next::StartProof,
        (action == Next::StartProof) == (
            record == Record::OwnedRound && intent == Intent::AttemptProof
            && evidence.public_target_matches && evidence.write_in_scope
            && (evidence.proof_target == ProofTarget::Open
                || evidence.proof_target == (ProofTarget::Solved { formalization_requested: true }))
        ),
        record == Record::OwnedRound && intent == Intent::AttemptProof
            && evidence.public_target_matches && action != Next::StartProof
            ==> action == Next::ReturnPublicTarget,
        action == Next::ReturnPublicTarget ==> record == Record::OwnedRound && evidence.public_target_matches,
        record == Record::OwnedRound && intent == Intent::Submit ==> action == Next::ReturnRound,
        record == Record::Candidate && !evidence.eligible_candidate ==> action == Next::Search,
        record == Record::Candidate && intent == Intent::Recommend && evidence.eligible_candidate
            ==> action == Next::Recommend,
        record == Record::Candidate && intent != Intent::Recommend && evidence.eligible_candidate
            && evidence.paper == Paper::Listed ==> action == Next::Search,
        record == Record::Candidate && intent != Intent::Recommend && evidence.eligible_candidate
            && evidence.paper == Paper::Unknown ==> action == Next::Hold,
        record == Record::OwnedRound && !evidence.public_target_matches
            && (intent == Intent::TrackPublication || intent == Intent::AttemptProof)
            ==> action == Next::FollowSelectedLocator,
{
    match record {
        Record::WriteUncertain => Next::ReconcileOriginalWrite,
        Record::SourcePending => Next::ReconcileSource,
        Record::Candidate => {
            if !evidence.eligible_candidate {
                Next::Search
            } else if matches!(intent, Intent::Recommend) {
                Next::Recommend
            } else if matches!(evidence.paper, Paper::Listed) {
                Next::Search
            } else if matches!(evidence.paper, Paper::Unknown) {
                Next::Hold
            } else if evidence.verified_account && evidence.resolved && evidence.write_in_scope
                && covers(evidence.expected, evidence.inventory) {
                Next::SubmitInventory
            } else {
                Next::Hold
            }
        },
        Record::OwnedRound => {
            match intent {
                Intent::Recommend | Intent::Submit => Next::ReturnRound,
                Intent::TrackPublication | Intent::AttemptProof => {
                    if !evidence.public_target_matches {
                        Next::FollowSelectedLocator
                    } else if matches!(intent, Intent::AttemptProof) && evidence.write_in_scope
                        && matches!(evidence.proof_target,
                            ProofTarget::Open | ProofTarget::Solved { formalization_requested: true }) {
                        Next::StartProof
                    } else {
                        Next::ReturnPublicTarget
                    }
                },
            }
        },
    }
}

/// Persist the intent before sending the POST. A lost reply or inconclusive
/// lookup retains the same handle. Only a confirmed non-write makes this
/// candidate eligible for another submission decision.
pub enum Recovery {
    Unknown,
    /// The inventory is confirmed but required PDF or text readback is incomplete.
    OwnedPendingSource,
    /// All required source checks for the original route have passed.
    OwnedMatchingInventory,
    OriginalEndedWithoutEffect,
}

pub fn reconcile(observation: Recovery) -> (record: Record)
    ensures
        (record == Record::OwnedRound) == (observation == Recovery::OwnedMatchingInventory),
        (record == Record::SourcePending) == (observation == Recovery::OwnedPendingSource),
        (record == Record::Candidate) == (observation == Recovery::OriginalEndedWithoutEffect),
        (record == Record::WriteUncertain) == (observation == Recovery::Unknown),
{
    match observation {
        Recovery::Unknown => Record::WriteUncertain,
        Recovery::OwnedPendingSource => Record::SourcePending,
        Recovery::OwnedMatchingInventory => Record::OwnedRound,
        Recovery::OriginalEndedWithoutEffect => Record::Candidate,
    }
}

}
