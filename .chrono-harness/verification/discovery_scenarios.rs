//! Exercises the boundary between an uncertain submission and an admitted target.
#[path = "../../skills/lean4human-auto/references/discovery.rs"]
mod discovery;
use discovery::*;
use discovery::AnswerSearch::NoMatch;
use vstd::prelude::*;

verus! {

/// Intake or local success alone never allows a PR. A new, verified pair
/// can go to the fork only after a full search. Require verified fallback scope for a legacy checker.
pub fn before_submission(search: AnswerSearch, own_verified: bool, eligible: bool) {
    let p = Priority { own_verified, submitted_at: None, search };
    let first = combined_submission(p, eligible, false, NoteSupport::Ready, false, true);
    let early_pr = combined_submission(p, eligible, false, NoteSupport::Ready, false, false);
    let obsolete = combined_submission(p, eligible, false, NoteSupport::Obsolete, false, true);
    assert(early_pr == PairAction::Hold);
    assert(obsolete == PairAction::Hold);
    if own_verified && eligible && matches!(search, NoMatch | AnswerSearch::ProgressOnly) {
        assert(first == PairAction::PushForPrecheck);
    } else {
        assert(first == PairAction::Hold);
    }
}

/// A bare writing-enabled run can use this route after independently verifying
/// the legacy capabilities. Unknown support and an upgrade opt-out hold.
pub fn legacy_topic_proof_first() {
    let local = Priority { own_verified: true, submitted_at: None, search: NoMatch };
    let clear_push = combined_submission(local, true, false, NoteSupport::Obsolete, true, true);
    assert(clear_push == PairAction::PushProofForPrecheck);
    let unknown = combined_submission(local, true, false, NoteSupport::Unknown, true, true);
    assert(unknown == PairAction::Hold);
    let opt_out = combined_submission(local, true, false, NoteSupport::Obsolete, false, true);
    assert(opt_out == PairAction::Hold);
    let missing_rights = combined_submission(local, false, false, NoteSupport::Obsolete, true, true);
    assert(missing_rights == PairAction::Hold);
    let before_ready = combined_submission(local, true, false, NoteSupport::Obsolete, true, false);
    assert(before_ready == PairAction::Hold);

    let first = Priority { submitted_at: Some(10), ..local };
    let submit = combined_submission(first, true, false, NoteSupport::Obsolete, true, false);
    assert(submit == PairAction::SubmitProof);
    let tie = Priority { search: AnswerSearch::Published { earliest: 10 }, ..first };
    let reject = combined_submission(tie, true, false, NoteSupport::Obsolete, true, false);
    assert(reject == PairAction::Hold);
    let pending = combined_submission(first, true, true, NoteSupport::Obsolete, true, false);
    assert(pending == PairAction::Reconcile);
    let modern = combined_submission(local, true, false, NoteSupport::Ready, true, true);
    assert(modern == PairAction::PushForPrecheck);
}

/// Identical decision for the first PR and a later missing note. Even a
/// one-second head start matters. Equal times do not establish priority.
pub fn compare_submission_times(ours: i64, other: i64) {
    let p = Priority {
        own_verified: true, submitted_at: Some(ours),
        search: AnswerSearch::Published { earliest: other },
    };
    let pair = combined_submission(p, true, false, NoteSupport::Ready, false, false);
    let note = supplement(p, true, false, true, true, true, false, NoteSupport::Ready, false);
    let fix = supplement(p, true, false, true, true, true, false, NoteSupport::Obsolete, true);
    if other <= ours {
        assert(pair == PairAction::Hold);
        assert(note == Supplement::Hold);
        assert(fix == Supplement::Hold);
    } else {
        assert(pair == PairAction::Submit);
        assert(note == Supplement::Submit);
        assert(fix == Supplement::Upgrade);
    }
}

/// Reconciliation survives lost rights, stale search results and a changed base.
pub fn recover_pair(p: Priority, eligible: bool, support: NoteSupport, initial_push: bool) {
    let existing = combined_submission(p, eligible, true, support, true, initial_push);
    assert(existing == PairAction::Reconcile);
    let pair = combined_submission(p, eligible, false, support, false, false);
    let clear = match p.search {
        AnswerSearch::SearchDue | AnswerSearch::Inconclusive => false,
        AnswerSearch::Published { earliest } => match p.submitted_at {
            Some(t) => t < earliest,
            None => false,
        },
        NoMatch | AnswerSearch::ProgressOnly => p.submitted_at.is_some(),
    };
    if eligible && p.own_verified && clear && matches!(support, NoteSupport::Ready) {
        assert(pair == PairAction::Submit);
    } else {
        assert(pair == PairAction::Hold);
    }
}

/// Recheck at the write boundary even if the previous turn found it eligible.
pub fn supplemental_paper(
    priority: Priority, in_scope: bool, own_receipt: bool, absent: bool, rights: bool,
    pending: bool, support: NoteSupport, upgrade_allowed: bool,
) {
    let ready = matches!(support, NoteSupport::Ready);
    let fixable = matches!(support, NoteSupport::Obsolete) && upgrade_allowed;
    let action = supplement(
        priority, in_scope, false, own_receipt, absent, rights, pending, support, upgrade_allowed,
    );
    if pending {
        assert(action == Supplement::Reconcile);
    } else if !solved_first(priority) || !in_scope || !own_receipt || !absent || !rights {
        assert(action == Supplement::Hold);
    } else if ready {
        assert(action == Supplement::Submit);
    } else if fixable {
        assert(action == Supplement::Upgrade);
    } else {
        assert(action == Supplement::Hold);
    }
}

const AUTO: AuthorEvidence = AuthorEvidence {
    current: true, text: true, conclusions: true, order: true, uses: true,
    delegated: true, personal_required: false, personally_confirmed: false,
};

/// A mixed research mandate excludes solution papers. Old author data
/// and an existing approval cannot reactivate the saved split or a pair.
pub fn no_solution_paper(
    same_user: bool, old_name: bool, saved_name: bool, display: Option<bool>,
    support: NoteSupport, pending: bool, proof: bool, inventory: bool,
) {
    let author = public_name(false, same_user, old_name, saved_name, true, display, true);
    assert(author == Byline::Excluded);
    let choice = edition(author, &[AUTO], true, true, true, true);
    assert(choice == Edition::Hold);

    let p = Priority { own_verified: true, submitted_at: Some(10), search: NoMatch };
    let permit = matches!(choice, Edition::Files | Edition::JointReview);
    let pair = combined_submission(p, permit, pending, support, true, false);
    let note = supplement(p, false, permit, true, true, true, pending, support, true);
    if pending {
        assert(pair == PairAction::Reconcile && note == Supplement::Reconcile);
    } else {
        assert(pair == PairAction::Hold && note == Supplement::Hold);
    }

    let locators = [1u64];
    let candidate = Evidence {
        paper: Paper::Absent,
        eligible_candidate: true,
        verified_account: true,
        expected: &locators,
        inventory: &locators,
        resolved: true,
        write_in_scope: inventory,
        public_target_matches: false,
        proof_target: ProofTarget::Ineligible,
    };
    let target = Evidence {
        paper: Paper::Listed, public_target_matches: true,
        proof_target: ProofTarget::Open, write_in_scope: proof, ..candidate
    };
    let intake = next(Intent::Submit, Record::Candidate, candidate);
    let lean = next(Intent::AttemptProof, Record::OwnedRound, target);
    assert((intake == Next::SubmitInventory) == inventory);
    assert((lean == Next::StartProof) == proof);
}

/// In a writing task, use the confirmed home name or the permitted
/// sources for a separately authorized account or GitHub task.
pub fn author_name_sources() {
    let home = public_name(true, true, true, true, true, Some(true), true);
    let saved = public_name(true, true, false, true, true, Some(true), true);
    let display = public_name(true, true, false, false, true, Some(true), true);
    let login = public_name(true, true, false, false, true, Some(false), true);
    let missing = public_name(true, true, false, false, false, Some(true), false);
    let no_login = public_name(true, true, false, false, true, Some(false), false);
    let lookup_failed = public_name(true, true, false, false, true, None, true);
    let account_changed = public_name(true, false, true, true, true, Some(true), true);
    let login_only = public_name(true, true, false, false, false, None, true);
    assert(home == Byline::Task);
    assert(saved == Byline::Preference);
    assert(display == Byline::Display);
    assert(login == Byline::Login);
    assert(missing == Byline::Missing);
    assert(no_login == Byline::Missing);
    assert(lookup_failed == Byline::Unresolved);
    assert(account_changed == Byline::Unresolved);
    assert(login_only == Byline::Login);
}

/// An effective mandate covers publication of the exact outgoing note
/// without a personal read. Publication by the platform still needs review.
pub fn automatic_edition() {
    let personal = AuthorEvidence {
        personal_required: true, personally_confirmed: true, delegated: false, ..AUTO
    };
    let paper = edition(Byline::Task, &[AUTO, personal], true, true, true, true);
    let files = edition(Byline::Task, &[AUTO], false, true, true, true);
    let private = edition(Byline::Task, &[AUTO], false, true, true, false);
    let empty = edition(Byline::Task, &[], true, true, true, true);
    assert(paper == Edition::JointReview);
    assert(files == Edition::Files);
    assert(private == Edition::Hold);
    assert(empty == Edition::NeedApproval);
}

/// The second author may have retained a personal step, lost the grant,
/// or excluded a change. No first-author instruction overrides that fact.
pub fn coauthor_on_revision(other: AuthorEvidence, pending: bool) {
    let paper = edition(Byline::Task, &[AUTO, other], true, true, true, false);
    let files = edition(Byline::Task, &[other, AUTO], false, true, true, true);
    let can_send = matches!(paper, Edition::JointReview);
    let first = Priority { own_verified: true, submitted_at: Some(10), search: NoMatch };
    let pair = combined_submission(first, can_send, pending, NoteSupport::Ready, false, false);
    let note = supplement(first, true, false, true, true, can_send, pending, NoteSupport::Ready, false);
    if pending {
        assert(pair == PairAction::Reconcile && note == Supplement::Reconcile);
    }
    if !other.current || !other.text || !other.order || !other.conclusions || !other.uses
        || (!other.personally_confirmed && (other.personal_required || !other.delegated)) {
        assert(paper == Edition::NeedApproval && files == Edition::NeedApproval);
        assert(!pending ==> pair == PairAction::Hold && note == Supplement::Hold);
    } else {
        assert(paper == Edition::JointReview && files == Edition::Files);
        assert(!pending ==> pair == PairAction::Submit && note == Supplement::Submit);
    }
}

/// Restoration of one draft must not consume its prior proof or interpret
/// a supplied byline as approval of the finalized edition.
pub fn saved_unsigned_note() {
    let unsigned = edition(Byline::Missing, &[], false, false, false, true);
    let name = public_name(true, true, false, false, true, Some(false), true);
    let prior = AuthorEvidence { personal_required: true, ..AUTO };
    let confirmed = AuthorEvidence { personally_confirmed: true, ..prior };
    let edited_text = AuthorEvidence { text: false, ..confirmed };
    let old = edition(name, &[confirmed], true, false, false, false);
    let unsigned_files = edition(name, &[prior], true, false, false, true);
    let files = edition(name, &[confirmed], true, false, false, true);
    let supported = edition(name, &[confirmed], true, false, true, true);
    let changed = edition(name, &[edited_text], true, false, true, true);
    let switched = edition(Byline::Unresolved, &[confirmed], true, true, true, true);
    let structured = edition(Byline::Task, &[confirmed], true, true, false, false);
    let no_files = edition(name, &[confirmed], false, true, true, false);
    assert(unsigned == Edition::NeedName);
    assert(old == Edition::NeedMetadata);
    assert(unsigned_files == Edition::NeedApproval);
    assert(files == Edition::Files);
    assert(supported == Edition::JointReview);
    assert(changed == Edition::NeedApproval);
    assert(switched == Edition::Hold);
    assert(structured == Edition::JointReview);
    assert(no_files == Edition::Hold);

    let original = Priority { own_verified: true, submitted_at: Some(10), search: NoMatch };
    let publish = matches!(supported, Edition::JointReview);
    let ready = supplement(original, false, true, true, true, publish, false, NoteSupport::Ready, false);
    let uncertain = supplement(original, false, true, true, true, publish, true, NoteSupport::Ready, false);
    let delivered = supplement(original, false, true, true, false, publish, false, NoteSupport::Ready, false);
    let revoked = supplement(original, false, false, true, true, publish, false, NoteSupport::Ready, false);
    let edited = supplement(original, false, true, true, true, matches!(changed, Edition::JointReview),
        false, NoteSupport::Ready, false);
    assert(ready == Supplement::Submit);
    assert(uncertain == Supplement::Reconcile);
    assert(delivered == Supplement::Hold);
    assert(revoked == Supplement::Hold);
    assert(edited == Supplement::Hold);
}

/// An available template authorizes one original request only. A concurrent
/// or uncertain operation must be reconciled before considering another.
pub fn accepted_topic_upgrade() {
    let first = template_step(TemplateStatus::Available, true, false);
    let denied = template_step(TemplateStatus::Available, false, false);
    let lost_reply = template_step(TemplateStatus::Available, true, true);
    let queued = template_step(TemplateStatus::Pending, true, false);
    let current = template_step(TemplateStatus::Current, true, false);
    let landed = template_step(TemplateStatus::Merged, true, true);
    let stale = template_step(TemplateStatus::Stale, true, true);
    let closed = template_step(TemplateStatus::Closed, true, false);
    assert(first == TemplateStep::Request);
    assert(denied == TemplateStep::Hold);
    assert(lost_reply == TemplateStep::Reconcile);
    assert(queued == TemplateStep::Reconcile);
    assert(current == TemplateStep::VerifyMain);
    assert(landed == TemplateStep::VerifyMain);
    assert(stale == TemplateStep::Hold);
    assert(closed == TemplateStep::Hold);
}

/// A saved split can resume without idle scanning after matching first acceptance.
pub fn resume_split_paper() {
    let first = Priority {
        own_verified: true, submitted_at: Some(10),
        search: AnswerSearch::Published { earliest: 11 },
    };
    let missing = supplement(first, false, true, false, true, true, false, NoteSupport::Obsolete, true);
    assert(missing == Supplement::Hold);
    let needs_upgrade = supplement(first, false, true, true, true, true, false, NoteSupport::Obsolete, true);
    assert(needs_upgrade == Supplement::Upgrade);
    let in_flight = supplement(first, false, true, true, true, true, true, NoteSupport::Ready, true);
    assert(in_flight == Supplement::Reconcile);
    let upgraded = supplement(first, false, true, true, true, true, false, NoteSupport::Ready, true);
    assert(upgraded == Supplement::Submit);
    let withdrawn = supplement(first, false, false, true, true, true, false, NoteSupport::Ready, true);
    assert(withdrawn == Supplement::Hold);
    let existing = supplement(first, false, true, true, false, true, false, NoteSupport::Ready, true);
    assert(existing == Supplement::Hold);
    let later = Priority { search: AnswerSearch::Published { earliest: 9 }, ..first };
    let ineligible = supplement(later, false, true, true, true, true, false, NoteSupport::Obsolete, true);
    assert(ineligible == Supplement::Hold);
}

pub fn discovered_paper(listed: bool, complete_lookup: bool) {
    let locators = [1u64, 2, 3, 4];
    let evidence = Evidence {
        paper: if listed { Paper::Listed } else if complete_lookup { Paper::Absent } else { Paper::Unknown },
        eligible_candidate: true,
        verified_account: true,
        expected: &locators,
        inventory: &locators,
        resolved: true,
        write_in_scope: true,
        public_target_matches: false,
        proof_target: ProofTarget::Ineligible,
    };
    let action = next(Intent::Submit, Record::Candidate, evidence);
    assert(listed ==> action == Next::Search);
    assert(!listed && !complete_lookup ==> action == Next::Hold);
    assert(!listed && complete_lookup ==> action == Next::SubmitInventory);
}

/// Definition, theorem, linked question, appendix lemma, in source order.
pub fn mixed_inventory() {
    let expected = [1u64, 2, 3, 4];
    let question_only = [3u64];
    let repeated = [1u64, 2, 3, 3];
    let reordered = [1u64, 3, 2, 4];
    let full = covers(&expected, &expected);
    let partial = covers(&expected, &question_only);
    let duplicate = covers(&expected, &repeated);
    let swapped = covers(&expected, &reordered);
    assert(full && !partial && !duplicate && !swapped);
}

pub fn interrupted_submission(intent: Intent, evidence: Evidence) {
    let record = reconcile(Recovery::Unknown);
    let action = next(intent, record, evidence);
    assert(action == Next::ReconcileOriginalWrite);
}

pub fn pending_material(intent: Intent, evidence: Evidence) {
    let record = reconcile(Recovery::OwnedPendingSource);
    let action = next(intent, record, evidence);
    assert(action == Next::ReconcileSource);
}

/// A current root must reach its own handoff without an invitation.
pub fn public_tree_revision(complete: bool, eligible: bool, busy: bool) {
    let tree = revision_route(true, false, true, true, true, true);
    let choice = revision_parent(tree, complete, eligible, busy);
    assert(choice != Selection::Prepare);
    if !complete {
        assert(choice == Selection::ResumeRead);
    } else if !eligible || busy {
        assert(choice == Selection::Skip);
    } else {
        assert(choice != Selection::Skip);
        assert(choice == Selection::PrepareTree);
    }
}

/// A peer's successor, another parent or a missing receipt never clears
/// the saved write. A matching submission still needs source readback.
pub fn recover_public_tree(owned: bool, root: bool, parent: bool, source: bool, evidence: Evidence) {
    let result = tree_receipt(owned, root, parent, source);
    let record = reconcile(result);
    let action = next(Intent::Submit, record, evidence);
    if !owned || !root || !parent {
        assert(action == Next::ReconcileOriginalWrite);
    } else if !source {
        assert(action == Next::ReconcileSource);
    } else {
        assert(action == Next::ReturnRound);
    }
}

/// A whole legacy page of public roots can be consumed without inventory reads.
/// The next page's flat control still needs its own eligibility check.
pub fn revision_directory(history: bool, eligible: bool, busy: bool) {
    let tree = revision_route(true, false, true, true, true, false);
    assert(tree == RevisionRoute::Tree);
    let skipped = revision_parent(tree, history, eligible, busy);
    assert(skipped == Selection::Skip);
    let flat = revision_route(true, true, false, false, false, false);
    assert(flat == RevisionRoute::Inventory);
    let parent = revision_parent(flat, true, true, false);
    assert(parent == Selection::Prepare);
}

/// Missing, invalid or conflicting fields must never authorize a handoff.
pub fn incomplete_revision_row(
    valid: bool, count: bool, work: bool, tree: bool, revision: bool,
    current: bool, history: bool, eligible: bool, busy: bool,
) {
    let route = revision_route(valid, count, work, tree, revision, current);
    if !valid || (count && (work || tree || revision)) || (!count && !(work && tree && revision)) {
        assert(route == RevisionRoute::Incomplete);
        let choice = revision_parent(route, history, eligible, busy);
        assert(choice == Selection::ResumeRead);
    }
}

pub fn revision_handoff(
    complete_history: bool, eligible_parent: bool, active_candidate: bool,
    changed: bool, resolved: bool, grant: bool, scope: bool,
) {
    let selection = revision_parent(
        RevisionRoute::Inventory, complete_history, eligible_parent, active_candidate,
    );
    assert(!complete_history ==> selection == Selection::ResumeRead);
    assert(complete_history && (!eligible_parent || active_candidate)
        ==> selection == Selection::Skip);
    if matches!(selection, Selection::Prepare) {
        let locators = [1u64];
        let evidence = Evidence {
            paper: Paper::Revision,
            eligible_candidate: changed,
            verified_account: true,
            expected: &locators,
            inventory: &locators,
            resolved,
            write_in_scope: grant && scope,
            public_target_matches: false,
            proof_target: ProofTarget::Ineligible,
        };
        let action = next(Intent::Submit, Record::Candidate, evidence);
        assert((action == Next::SubmitInventory)
            == (complete_history && eligible_parent && !active_candidate
                && changed && resolved && grant && scope));
    }
    assert(complete_history && eligible_parent && !active_candidate
        ==> selection == Selection::Prepare);
}

pub fn publication_to_proof(
    public_match: bool, eligible: bool, in_scope: bool, solved: bool, formalization_requested: bool,
) {
    let locators = [1u64];
    let evidence = Evidence {
        paper: Paper::Listed,
        eligible_candidate: true,
        verified_account: true,
        expected: &locators,
        inventory: &locators,
        resolved: true,
        write_in_scope: in_scope,
        public_target_matches: public_match,
        proof_target: if !eligible {
            ProofTarget::Ineligible
        } else if solved {
            ProofTarget::Solved { formalization_requested }
        } else {
            ProofTarget::Open
        },
    };
    let record = reconcile(Recovery::OwnedMatchingInventory);
    let action = next(Intent::AttemptProof, record, evidence);
    assert((action == Next::StartProof)
        == (public_match && eligible && in_scope && (!solved || formalization_requested)));
    assert(public_match && solved && !formalization_requested ==> action == Next::ReturnPublicTarget);
    assert(!public_match ==> action == Next::FollowSelectedLocator);
}

}
