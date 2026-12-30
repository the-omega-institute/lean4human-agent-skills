//! Decision reference for discovery, public revisions and topic papers.
//! The caller supplies observations from the original edition, account and receipts.
//! A ready match includes the edition, selected locator, disposition, permanent ID
//! and public readback. Reassess the answer for that exact target on resume.
use vstd::prelude::*;

verus! {

#[derive(Clone, Copy)]
pub enum NoteSupport {
    Unknown,
    Obsolete,
    Ready,
}

pub enum PairAction {
    Hold,
    Reconcile,
    PushForPrecheck,
    Submit,
    PushProofForPrecheck,
    SubmitProof,
}

/// Complete search for the same question after verifying our solution.
/// Exclude unfinished attempts and copies. For other complete answers take
/// the earliest publication across all sources, in common UTC units.
#[derive(Clone, Copy)]
pub enum AnswerSearch {
    SearchDue,
    Inconclusive,
    ProgressOnly,
    NoMatch,
    Published { earliest: i64 },
}

#[derive(Clone, Copy)]
pub struct Priority {
    pub own_verified: bool,
    // First public submission of the complete Lean files. No timestamp
    // before the initial push, or if the event cannot be verified.
    pub submitted_at: Option<i64>,
    pub search: AnswerSearch,
}

pub open spec fn has_priority(p: Priority) -> bool {
    p.own_verified && p.submitted_at.is_some() && match p.search {
        AnswerSearch::Published { earliest } => p.submitted_at.unwrap() < earliest,
        AnswerSearch::NoMatch | AnswerSearch::ProgressOnly => true,
        _ => false,
    }
}

/// Apply to the proof submission, even when the paper comes much later.
pub fn solved_first(p: Priority) -> (first: bool)
    ensures first == has_priority(p),
{
    match p.submitted_at {
        None => false,
        Some(ours) => p.own_verified && match p.search {
            AnswerSearch::SearchDue | AnswerSearch::Inconclusive => false,
            AnswerSearch::Published { earliest } => ours < earliest,
            AnswerSearch::NoMatch | AnswerSearch::ProgressOnly => true,
        },
    }
}

/// Eligibility includes rights, scope, a matching base and required checks
/// for the current step. Legacy proof-first additionally requires evidence
/// of Lean-only support, a matching official fix and maintenance in scope.
/// Missing or uncertain support cannot start a proof-first submission.
pub fn combined_submission(
    priority: Priority, eligible: bool, existing_submission: bool,
    support: NoteSupport, legacy_proof_first: bool, initial_push: bool,
) -> (action: PairAction)
    ensures
        (action == PairAction::Reconcile) == existing_submission,
        (action == PairAction::PushForPrecheck) == (!existing_submission && eligible
            && support == NoteSupport::Ready && initial_push && priority.own_verified
            && priority.submitted_at.is_none()
            && (priority.search == AnswerSearch::NoMatch || priority.search == AnswerSearch::ProgressOnly)),
        (action == PairAction::Submit) == (!existing_submission && eligible
            && support == NoteSupport::Ready && !initial_push && has_priority(priority)),
        (action == PairAction::PushProofForPrecheck) == (!existing_submission && eligible
            && support == NoteSupport::Obsolete && legacy_proof_first && initial_push
            && priority.own_verified && priority.submitted_at.is_none()
            && (priority.search == AnswerSearch::NoMatch || priority.search == AnswerSearch::ProgressOnly)),
        (action == PairAction::SubmitProof) == (!existing_submission && eligible
            && support == NoteSupport::Obsolete && legacy_proof_first
            && !initial_push && has_priority(priority)),
{
    if existing_submission {
        return PairAction::Reconcile;
    }
    if !eligible || !(matches!(support, NoteSupport::Ready)
        || (matches!(support, NoteSupport::Obsolete) && legacy_proof_first)) {
        return PairAction::Hold;
    }
    if initial_push {
        if !priority.own_verified || priority.submitted_at.is_some()
            || !matches!(priority.search, AnswerSearch::NoMatch | AnswerSearch::ProgressOnly) {
            return PairAction::Hold;
        }
        if matches!(support, NoteSupport::Ready) {
            PairAction::PushForPrecheck
        } else {
            PairAction::PushProofForPrecheck
        }
    } else if !solved_first(priority) {
        PairAction::Hold
    } else if matches!(support, NoteSupport::Ready) {
        PairAction::Submit
    } else {
        PairAction::SubmitProof
    }
}

#[derive(Clone, Copy)]
pub enum Byline {
    Excluded,
    Unresolved,
    Missing,
    Task,
    Preference,
    Display,
    Login,
}

/// Apply the effective task scope before consulting any author source.
/// Excluding a paper leaves proof and inventory permissions independent.
/// For a paper, require an unambiguous, unchanged
/// identity. Only supply a permitted, nonempty same-account preference.
/// The two GitHub permissions are independent. A failed public lookup is
/// distinct from an observed empty display name.
pub fn public_name(
    writing_in_scope: bool, identity_matches: bool, explicit: bool, preference: bool,
    allow_display: bool, display_present: Option<bool>, allow_login: bool,
) -> (source: Byline)
    ensures
        (source == Byline::Excluded) == !writing_in_scope,
        writing_in_scope ==> {
            &&& (source == Byline::Unresolved) == (!identity_matches ||
                (!explicit && !preference && allow_display && display_present.is_none()))
            &&& (source == Byline::Task) == (identity_matches && explicit)
            &&& (source == Byline::Preference) == (identity_matches && !explicit && preference)
            &&& (source == Byline::Display) == (identity_matches && !explicit && !preference
                && allow_display && display_present == Some(true))
            &&& (source == Byline::Login) == (identity_matches && !explicit && !preference
                && (!allow_display || display_present == Some(false)) && allow_login)
            &&& (source == Byline::Missing) == (identity_matches && !explicit && !preference
                && (!allow_display || display_present == Some(false)) && !allow_login)
        },
{
    if !writing_in_scope {
        return Byline::Excluded;
    }
    if !identity_matches {
        return Byline::Unresolved;
    }
    if explicit {
        return Byline::Task;
    }
    if preference {
        return Byline::Preference;
    }
    if allow_display {
        match display_present {
            None => return Byline::Unresolved,
            Some(true) => return Byline::Display,
            Some(false) => {},
        }
    }
    if allow_login { Byline::Login } else { Byline::Missing }
}

pub enum Edition {
    Hold,
    NeedName,
    NeedMetadata,
    NeedApproval,
    Files,
    JointReview,
}

/// Evidence for one person and one proposed action on the actual edition.
/// "current" requires the original actor, valid terms and no withdrawal.
/// A personal step required by the original mandate or the channel remains
/// mandatory. Delegation alone never establishes a personal confirmation.
#[derive(Clone, Copy)]
pub struct AuthorEvidence {
    pub current: bool,
    pub text: bool,
    pub conclusions: bool,
    pub order: bool,
    pub uses: bool,
    pub delegated: bool,
    pub personal_required: bool,
    pub personally_confirmed: bool,
}

pub open spec fn covers_action(e: AuthorEvidence) -> bool {
    e.current && e.text && e.conclusions && e.order && e.uses
        && (e.personally_confirmed || (e.delegated && !e.personal_required))
}

pub open spec fn all_covered(authors: &[AuthorEvidence]) -> bool {
    authors.len() > 0 && forall|i: int|
        0 <= i < authors.len() ==> covers_action(#[trigger] authors[i])
}

fn verify_authors(authors: &[AuthorEvidence]) -> (ready: bool)
    ensures ready == all_covered(authors),
{
    let mut i = 0;
    while i < authors.len()
        invariant
            i <= authors.len(),
            forall|j: int| 0 <= j < i ==> covers_action(#[trigger] authors[j]),
        decreases authors.len() - i,
    {
        let e = authors[i];
        if !e.current || !e.text || !e.conclusions || !e.order || !e.uses
            || (!e.personally_confirmed && (!e.delegated || e.personal_required)) {
            return false;
        }
        i += 1;
    }
    !authors.is_empty()
}

/// Only after scope, identity, priority and outstanding writes are checked.
/// Check the complete ordered list of people. Verify any project credit and
/// its separate grant first. joint_review requires deposit authority and
/// platform review support except for the name format. Evaluate a permitted
/// files-only route against its own evidence before preparing public commits.
pub fn edition(
    name: Byline, authors: &[AuthorEvidence], joint_review: bool, all_segmented: bool,
    unsegmented_supported: bool, files_independent: bool,
) -> (result: Edition)
    ensures
        (result == Edition::NeedName) == (name == Byline::Missing),
        name == Byline::Excluded || name == Byline::Unresolved ==> result == Edition::Hold,
        name != Byline::Excluded && name != Byline::Unresolved && name != Byline::Missing ==> {
            let ready = joint_review && (all_segmented || unsegmented_supported);
            let covered = all_covered(authors);
            &&& (result == Edition::Hold) == (!joint_review && !files_independent)
            &&& (result == Edition::JointReview) == (ready && covered)
            &&& (result == Edition::Files) == (!ready && files_independent && covered)
            &&& (result == Edition::NeedMetadata) == (joint_review && !ready && !files_independent)
            &&& (result == Edition::NeedApproval) == (!covered && (ready || files_independent))
        },
{
    match name {
        Byline::Excluded | Byline::Unresolved => return Edition::Hold,
        Byline::Missing => return Edition::NeedName,
        _ => {},
    }
    let ready = joint_review && (all_segmented || unsegmented_supported);
    if !ready && !files_independent {
        return if joint_review { Edition::NeedMetadata } else { Edition::Hold };
    }
    if !verify_authors(authors) {
        return Edition::NeedApproval;
    }
    if ready { Edition::JointReview } else { Edition::Files }
}

pub enum TemplateStatus {
    Available,
    Current,
    Pending,
    Merged,
    Stale,
    Closed,
}

pub enum TemplateStep {
    Hold,
    Request,
    Reconcile,
    VerifyMain,
}

/// Only for a matching, signed response on the original accepted topic.
/// Verification is a read. It cannot itself authorize a submission.
pub fn template_step(
    status: TemplateStatus, authorized: bool, outstanding: bool,
) -> (step: TemplateStep)
    ensures
        (step == TemplateStep::Request) == (status == TemplateStatus::Available
            && authorized && !outstanding),
        (step == TemplateStep::Reconcile) == (status == TemplateStatus::Pending
            || (status == TemplateStatus::Available && outstanding)),
        (step == TemplateStep::VerifyMain) == (status == TemplateStatus::Merged
            || status == TemplateStatus::Current),
        (step == TemplateStep::Hold) == (status == TemplateStatus::Stale
            || status == TemplateStatus::Closed
            || (status == TemplateStatus::Available && !authorized && !outstanding)),
{
    match status {
        TemplateStatus::Current | TemplateStatus::Merged => TemplateStep::VerifyMain,
        TemplateStatus::Pending => TemplateStep::Reconcile,
        TemplateStatus::Available if outstanding => TemplateStep::Reconcile,
        TemplateStatus::Available if authorized => TemplateStep::Request,
        _ => TemplateStep::Hold,
    }
}

pub enum Supplement {
    Hold,
    Reconcile,
    Upgrade,
    Submit,
}

/// One supplement at a possible public write. A saved proof-first delivery
/// is in scope only for its original task while its saved terms still apply. The
/// first-solver receipt must match the protected merge. Absence requires complete history. Rights cover the note. Upgrade permission also requires
/// a verified official fix and a supported maintenance route. A pending write
/// includes a maintenance PR until its protected merge has been verified.
pub fn supplement(
    priority: Priority, manual_or_idle_in_scope: bool, split_in_scope: bool,
    own_receipt: bool, absent: bool, rights: bool,
    pending: bool, support: NoteSupport, upgrade_allowed: bool,
) -> (action: Supplement)
    ensures
        (action == Supplement::Reconcile) == pending,
        (action == Supplement::Submit) == (!pending && has_priority(priority)
            && (manual_or_idle_in_scope || split_in_scope) && own_receipt
            && absent && rights && support == NoteSupport::Ready),
        (action == Supplement::Upgrade) == (!pending && has_priority(priority)
            && (manual_or_idle_in_scope || split_in_scope) && own_receipt
            && absent && rights && support == NoteSupport::Obsolete && upgrade_allowed),
{
    if pending {
        Supplement::Reconcile
    } else if (manual_or_idle_in_scope || split_in_scope)
        && own_receipt && absent && rights && solved_first(priority) {
        match support {
            NoteSupport::Ready => Supplement::Submit,
            NoteSupport::Obsolete if upgrade_allowed => Supplement::Upgrade,
            _ => Supplement::Hold,
        }
    } else {
        Supplement::Hold
    }
}

pub enum RevisionRoute {
    Inventory,
    Tree,
    CurrentTree,
    Incomplete,
}

/// Classify a directory row before requesting details. The caller checks
/// the round ID, expected status and values of all present fields. Presence
/// flags refer to keys, even if the corresponding value was invalid. Only
/// current-view rows on sites supporting root supersedes set current_view.
pub fn revision_route(
    valid: bool, point_count: bool, work_id: bool, tree_id: bool, revision: bool, current_view: bool,
) -> (route: RevisionRoute)
    ensures
        (route == RevisionRoute::Inventory) ==
            (valid && point_count && !work_id && !tree_id && !revision),
        (route == RevisionRoute::Tree) ==
            (valid && !point_count && work_id && tree_id && revision && !current_view),
        (route == RevisionRoute::CurrentTree) ==
            (valid && !point_count && work_id && tree_id && revision && current_view),
{
    if valid && point_count && !work_id && !tree_id && !revision {
        RevisionRoute::Inventory
    } else if valid && !point_count && work_id && tree_id && revision {
        if current_view { RevisionRoute::CurrentTree } else { RevisionRoute::Tree }
    } else {
        RevisionRoute::Incomplete
    }
}

pub enum Selection {
    ResumeRead,
    Skip,
    Prepare,
    PrepareTree,
}

/// For one fixed edition, an eligible parent is the newest public round,
/// still requesting changes and accepting revisions within the run's scope.
/// A complete read requires flat history or a current lookup and pinned
/// public tree evidence. Only Prepare takes the flat path through next.
pub fn revision_parent(
    route: RevisionRoute, complete_read: bool, eligible_parent: bool, active_candidate: bool,
) -> (choice: Selection)
    ensures
        (choice == Selection::ResumeRead) == (route == RevisionRoute::Incomplete
            || ((route == RevisionRoute::Inventory || route == RevisionRoute::CurrentTree)
                && !complete_read)),
        (choice == Selection::Skip) == (route == RevisionRoute::Tree
            || ((route == RevisionRoute::Inventory || route == RevisionRoute::CurrentTree) && complete_read
                && (!eligible_parent || active_candidate))),
        (choice == Selection::Prepare) == (route == RevisionRoute::Inventory
            && complete_read && eligible_parent && !active_candidate),
        (choice == Selection::PrepareTree) == (route == RevisionRoute::CurrentTree
            && complete_read && eligible_parent && !active_candidate),
{
    match route {
        RevisionRoute::Tree => Selection::Skip,
        RevisionRoute::Incomplete => Selection::ResumeRead,
        _ if !complete_read => Selection::ResumeRead,
        _ if active_candidate || !eligible_parent => Selection::Skip,
        RevisionRoute::CurrentTree => Selection::PrepareTree,
        RevisionRoute::Inventory => Selection::Prepare,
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

/// Interpret the exact root review receipt on the original account. A
/// conflicting or missing receipt cannot establish that a POST had no effect.
pub fn tree_receipt(
    owned: bool, frozen_root_matches: bool, parent_matches: bool, source_verified: bool,
) -> (result: Recovery)
    ensures
        (result == Recovery::Unknown) == (!owned || !frozen_root_matches || !parent_matches),
        (result == Recovery::OwnedPendingSource) ==
            (owned && frozen_root_matches && parent_matches && !source_verified),
        (result == Recovery::OwnedMatchingInventory) ==
            (owned && frozen_root_matches && parent_matches && source_verified),
{
    if !owned || !frozen_root_matches || !parent_matches {
        Recovery::Unknown
    } else if source_verified {
        Recovery::OwnedMatchingInventory
    } else {
        Recovery::OwnedPendingSource
    }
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
