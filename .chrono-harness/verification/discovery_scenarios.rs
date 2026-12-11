//! Exercises the boundary between an uncertain submission and an admitted target.
#[path = "../../skills/lean4human-auto/references/discovery.rs"]
mod discovery;
use discovery::*;
use vstd::prelude::*;

verus! {

pub fn interrupted_submission(intent: Intent, evidence: Evidence) {
    let record = reconcile(Recovery::Unknown);
    let action = next(intent, record, evidence);
    assert(action == Next::ReconcileOriginalWrite);
}

pub fn publication_to_proof(public_match: bool, eligible: bool, in_scope: bool) {
    let evidence = Evidence {
        eligible_candidate: true,
        verified_account: true,
        complete_inventory: true,
        write_in_scope: in_scope,
        public_target_matches: public_match,
        proof_eligible: eligible,
    };
    let record = reconcile(Recovery::OwnedMatchingInventory);
    let action = next(Intent::AttemptProof, record, evidence);
    assert((action == Next::StartProof) == (public_match && eligible && in_scope));
    assert(!public_match ==> action == Next::FollowSelectedLocator);
}

}
