//! Exercises the boundary between an uncertain submission and an admitted target.
#[path = "../../skills/lean4human-auto/references/discovery.rs"]
mod discovery;
use discovery::*;
use discovery::AnswerSearch::NoMatch;
use vstd::prelude::*;

verus! {

/// Our proof was complete by May 2. A different solver first answered May 3.
pub fn dated_answers() {
    let ours = Priority {
        own_verified: true,
        search: AnswerSearch::Dated { own_latest: 2, other_earliest: 3 },
    };
    let later = combined_submission(
        ours, true, true, false, NoteSupport::Ready, false, Upgrade::None,
    );
    assert(later == PairAction::Submit);
    let backfill = supplement(ours, true, true, true, true, false, NoteSupport::Ready, false);
    assert(backfill == Supplement::Submit);
}

/// A site receipt cannot beat a public solution from May 1 or break a tie.
pub fn earlier_than_our_site_receipt() {
    let theirs = Priority {
        own_verified: true,
        search: AnswerSearch::Dated { own_latest: 2, other_earliest: 1 },
    };
    let earlier = supplement(theirs, true, true, true, true, false, NoteSupport::Ready, false);
    assert(earlier == Supplement::Hold);
    let tie = Priority {
        own_verified: true,
        search: AnswerSearch::Dated { own_latest: 2, other_earliest: 2 },
    };
    let upgrade = supplement(tie, true, true, true, true, false, NoteSupport::Obsolete, true);
    assert(upgrade == Supplement::Hold);
}

/// Intake found no answer. The solver has since verified the proof, but the
/// search still predates that verification. No public pair is ready yet.
pub fn intake_search_only() {
    let action = combined_submission(
        Priority { own_verified: true, search: AnswerSearch::SearchDue },
        true, true, false, NoteSupport::Ready, false, Upgrade::None,
    );
    assert(action == PairAction::Hold);
}

/// The same evidence controls both public writes, even after a successful
/// upgrade. A still unfinished peer attempt leaves the pair available.
pub fn check_paper_priority(priority: Priority) {
    let send = combined_submission(
        priority, true, true, false, NoteSupport::Ready, false, Upgrade::None,
    );
    let request = combined_submission(
        priority, true, true, false, NoteSupport::Obsolete, true, Upgrade::None,
    );
    let resume = combined_submission(
        priority, true, true, false, NoteSupport::Ready, false, Upgrade::Verified,
    );
    let blocked = match priority.search {
        AnswerSearch::SearchDue | AnswerSearch::Inconclusive => true,
        AnswerSearch::Dated { own_latest, other_earliest } => other_earliest <= own_latest,
        _ => false,
    };
    if !priority.own_verified || blocked {
        assert(send == PairAction::Hold);
        assert(request == PairAction::Hold);
        assert(resume == PairAction::Hold);
    } else {
        assert(send == PairAction::Submit);
        assert(request == PairAction::Request);
        assert(resume == PairAction::Submit);
    }
}

/// Before the first solution there is no accepted author's receipt.
pub fn old_checker_blocks_pair() {
    let clear = Priority { own_verified: true, search: NoMatch };
    let request = combined_submission(clear, true, true, false, NoteSupport::Obsolete, true, Upgrade::None);
    assert(request == PairAction::Request);
    let signed_out = combined_submission(clear, true, true, false, NoteSupport::Ready, false, Upgrade::None);
    assert(signed_out == PairAction::Submit);
    let refused = combined_submission(clear, true, true, false, NoteSupport::Obsolete, false, Upgrade::None);
    assert(refused == PairAction::Hold);
    let unclear = combined_submission(clear, true, true, false, NoteSupport::Unknown, true, Upgrade::None);
    assert(unclear == PairAction::Hold);
}

/// A lost response, another writer or a stale receipt must not cause another write.
pub fn recover_pair(
    support: NoteSupport, record: Upgrade, allowed: bool, priority: Priority,
    eligible: bool, base_matches: bool,
) {
    let clear = Priority { own_verified: true, search: NoMatch };
    let duplicate = combined_submission(
        priority, eligible, base_matches, true, support, allowed, record,
    );
    assert(duplicate == PairAction::Reconcile);
    let interrupted = combined_submission(
        priority, eligible, base_matches, false, NoteSupport::Obsolete, allowed, Upgrade::Pending,
    );
    assert(interrupted == PairAction::Reconcile);
    let blocked = combined_submission(clear, true, true, false, NoteSupport::Ready, true, Upgrade::Blocked);
    assert(blocked == PairAction::Hold);
    let reported = combined_submission(clear, true, true, false, NoteSupport::Ready, true, Upgrade::Reported);
    assert(reported == PairAction::Recheck);
    let drift = combined_submission(clear, true, false, false, NoteSupport::Ready, true, Upgrade::Verified);
    assert(drift == PairAction::Hold);
    let withdrawn = combined_submission(clear, false, true, false, NoteSupport::Ready, true, Upgrade::Verified);
    assert(withdrawn == PairAction::Hold);
    let obsolete = combined_submission(clear, true, true, false, NoteSupport::Obsolete, true, Upgrade::Verified);
    assert(obsolete == PairAction::Hold);
    let verified = combined_submission(clear, true, true, false, NoteSupport::Ready, true, Upgrade::Verified);
    assert(verified == PairAction::Submit);
}

/// Recheck at the write boundary even if the previous turn found it eligible.
pub fn supplemental_paper(
    priority: Priority, in_scope: bool, own_receipt: bool, absent: bool, rights: bool,
    pending: bool, support: NoteSupport, upgrade_allowed: bool,
) {
    let ready = matches!(support, NoteSupport::Ready);
    let fixable = matches!(support, NoteSupport::Obsolete) && upgrade_allowed;
    let action = supplement(
        priority, in_scope, own_receipt, absent, rights, pending, support, upgrade_allowed,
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

pub fn revision_handoff(
    complete_history: bool, eligible_parent: bool, active_candidate: bool,
    changed: bool, resolved: bool, grant: bool, scope: bool,
) {
    let selection = revision_parent(complete_history, eligible_parent, active_candidate);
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
