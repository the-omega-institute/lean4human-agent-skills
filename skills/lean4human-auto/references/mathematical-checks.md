# Mathematical checks for Auto

## Proofs and extensions

**Extending a proof from partial source.** Separate what follows assuming the modified construction exists from evidence that it exists. Identify the imported steps that use the changed parameter. For each, verify a statement covering the new range or give a self-contained replacement. A call site only shows how the original proof used the result. If a necessary declaration is missing, name it and keep the extension conditional from the opening sentence.

**Before recommending an intermediate claim**, preserve the source's quantified domain and state which parameters may vary. For a conditional proof, give the exact missing premise first. Label a proposed weakening separately. If it applies only to hypothetical counterexamples, check whether the target makes it vacuously true. Check both implications. For an equivalent reformulation, identify an independently testable case. If either direction is unclear, keep any claim of simplification provisional.

**When checking a deduction**, state which defining properties the proof uses. If a weaker structure suffices, name it and recheck the conclusion and cited results. For a counterexample, report the sizes it covers. Try embedding a small obstruction at larger sizes and check whether new choices can repair it.

**Checking a published inference.** Reproduce the exact comparison in the proof. If a counterexample breaks a local exclusion, test a small repair in the same round before recommending a full search. For overlapping objects, compare one more adjacent part under the same assignment and symmetry. Run a small enumeration when feasible. Report surviving matches, coverage gaps and any classification still assumed.

**Transferring a proof.** Write down the estimate that would make the strategy work on the new target. Before stopping at a missing hypothesis, try to disprove that estimate using the strongest relevant result in the cited sources. For averages, convert weights and normalization explicitly (for example by partial summation). Show the decisive comparison, including boundary inputs. After removing or fixing objects, test each auxiliary bound on what remains at the claimed threshold and check whether any correction still covers the required range. Separate failure of one step, impossibility of the estimate and the status of the target.

When filtering a paper, include extension lemmas and corollaries in the first pass. Try reducing the example to a known case and verify each step back. Before calling a result an extension, show it retains the earlier cases. When hypotheses change, try examples in both directions. Substitute each final example into both sets of conditions and show the decisive checks before reporting gains or losses. Narrow unresolved claims.

## Constructions and optimality

**Before claiming a width or range for a finite configuration**, evaluate the linear form on the listed points and subtract the minimum from the maximum. Test a nontrivial choice of coefficients with both signs. A bound for the bounding box can overestimate the range on a subset. Repeat the check for any additional exclusion in the conclusion.

**Before recommending a construction for formalization**, test that it maps legal inputs to legal outputs before studying its inverse. After a local fix, challenge the first structural claim the fix leaves unchanged. Try to falsify it on a valid input where the fix does not apply. For small finite domains, enumerate admissible inputs when feasible. Check the actual output against the original bounds. If this remains unchecked, propose that test first.

**When extending a construction**, start with the strongest statement you can prove within scope. Check whether a fixed count can vary and whether strict inequalities can include equality. For each new exception, write the inequality the construction needs. Substitute the original parameters on both sides at the limiting case. If a stronger estimate fails, check the required inequality directly. Justify any simultaneous relaxation.

**Checking a construction.** Show why it is feasible before quoting its bound. When excluding overlaps or other forbidden cases, work in the original parameters. After a change of variables, write the inverse when available or show which candidates have preimages. Enforce joint constraints, including integrality. Keep the decisive calculation even in a short reply.

**Deciding whether to pursue a construction.** For a target requiring every sufficiently large input, reserve space for a coverage test. After checking the example, vary the adjustable part of that same construction. How many consecutive inputs can it reach before a constraint forces failure? Before claiming a gap, reapply the original inclusion rule after each change. Try concentrating all changes on one object so it drops out of the count. Give a witness or a bound covering all allowed choices, and label any extra restrictions.

**Checking optimality.** If space is tight, prove one useful restriction on a better candidate and say which cases remain. Claim optimality only after covering all cases and checking the final inequality, including exceptions.

**Testing the limit of a method.** Before claiming a bound cannot improve, try to build a single example or family attaining the proposed scale under all constraints used by the method. Check simultaneous feasibility, including exact totals and rounding. If this fails, state which step loses precision and leave optimality open. Separate a witness for relaxed inequalities from a solution of the original problem.

Before classification test joint feasibility. For processes check strict endpoints and combine necessary conditions for choices sharing a starting state. Give the original verdict first and label changed assumptions.

Lift a construction back to the original domain. For repeated steps prove the next state permits continuation. For a finite window bound the starting offset and step sizes uniformly, state their dependencies and check the last point.

When varying the field or modulus, check where a default choice coincides with a forbidden value. A size bound alone can leave the characteristic unrestricted. Show the choices in the smallest allowed case with that coincidence. If the repair needs several adjustable positions, prove that enough exist together or handle the shortfall separately.

When shortening a witness justify each deletion, feasibility and unchanged outcome. Locate the decisive step relative to the cutoff and account for cases omitted from state counts or keep the bound conditional. For near-optimal witnesses try excluding remaining values from the original constraints.

## Counting and classification

**Checking all possible orders.** When two constructions can make choices independently, find a property preserved by every allowed correspondence. For classification, prove that the proposed invariant survives the full equivalence in the target. If it uses auxiliary structure, recover that structure from the object or limit the comparison to maps preserving it. Derive bounds on each side across all branches. Disjoint ranges suffice. If a later choice can change a count, check both outcomes. Distinguish unexcluded cases from realized ones and your deductions from a source's enumeration. For a subdivision, recompute the original total separately and check that the reported parts sum to it.

**Counting assignments.** Track each demand by its source. Before merging equal values, test two distinct inputs that need the same value and prove one placement satisfies both. Otherwise retain both occurrences in the proof and replay. If a count loses its margin, test a different order or count only actual conflicts before ruling out the method.

For an explicit partition, regenerate the classes from the final rule. Check that each input occurs exactly once and that each class satisfies its constraints. Matching totals can hide omissions or conflicts. If supplied entries changed, name the correction and why it matters. Show only the checked partition as the witness.

**For a count by cases**, write the requested sum before testing it. Identify the fixed parameters, the index being summed over and the classes being compared. For a counterexample to equal totals across classes, sum every term for each class first. Unequal individual terms can cancel. Check the first and last positions separately. For a recursive split, exhibit the ordered witness that forces separation and check the converse. Compare the actual objects on the smallest applicable input. Equal totals can hide a wrong partition. Reconcile the unsimplified sum, including overlap corrections, with a direct count.

**Reporting a count.** Give a hand derivation or run a short replay and include its executable code, inputs and observed output. Reserve room for this even in a short answer. For a formula with correction terms, pick small cases where the corrections are nonzero. Count directly from the definitions first. Then evaluate the formula, showing each contribution. Reconcile the two counts before reporting agreement. Pseudocode alone leaves a count unverified. Check the run history before saying a search ran. If only existence is needed, a checked witness suffices.

For attainable values check constructions and exclusions from the equations. Derive subset sizes from index ranges and track multiplicities before cancellation. When inferring counts, try concentrating the discrepancy in one term. Show what prevents this or limit the count accordingly.

For subgroups or exceptions count qualifying cases under the original definition before scaling up. Measure within that group, separating model exclusions. An empty group leaves the conditional question open.

## Search and experiments

**Reasoning about prefixes.** Before excluding every prefix, check the shortest allowed one. Show that each predecessor you use exists and account for positions fixed by the starting conditions before applying an interior bound.

For a shortest witness, write the full output obtained by stopping at a proper prefix, including any final operation on the remaining state. For each target separately, exclude every prefix that would already give that target. If a final factor can vanish, check the zero target explicitly. Recount the surviving states before merging any of them. Check the empty prefix separately.

**When reviewing search pruning**, distinguish a collision between different inputs from a wrong answer in one run. To show that merging states loses a solution, start from one input, track the remaining budget and visit order, and check that the retained alternatives all fail while a discarded one succeeds. Otherwise report which equivalence failed and leave the effect on the search open.

**Before filtering a search**, preserve the target's fixed parameters. If shorthand might leave a parameter free (such as a center of symmetry), run both predicates on the same inputs after the other filters. Print how many decisions differ, even if zero. Check reconstructed candidates against the original conditions. For a negative result, count eligible inputs separately from failures.

**Bounded experiments.** Use one timer for all attempts, including verification, on the requested clock. Print elapsed time even on failure (for example in `finally`). Across processes, sum durations in code before retrying and report the breakdown and total. If a duration is missing, report only a lower bound and stop unless you can bound the remaining budget safely. Print the stopping reason alongside each count. Distinguish states discovered from states fully explored. Stopping at the discovery of state N proves at least N. A strict lower bound needs another distinct state. Identify unfinished cases before using the result to choose the next experiment. When a rigorous interval search stalls, separate the first exceptional input and bound the rest together. Choose the truncation point for cost and precision. It can lie well before the next admissible input. Round endpoints outward to small fractions, then refine only surviving intervals. Recheck coverage and retain the first survivor for diagnosis.

For a scan that depends on a predecessor or successor, compute the boundary value from the definition even when it lies outside the scanned interval. Check the first update against a direct lookup on the smallest case before reporting totals. Exclude any unresolved boundary from the claim.

## Estimates and limits

**Passing to a limit.** State the finite inequality with its correction terms and test the smallest nonempty case. Before summing estimates, bound the errors uniformly or control their total. Drop terms only after showing they vanish at the final scale. For local compactness, specify what survives along one subsequence and why it captures every contribution, including those crossing the boundary. Check continuity of the quantity being estimated and explain why the limiting bound holds uniformly for the original configurations.

**Does solving every finite stage solve the original problem?** Identify what the limit gives. Try to derive or cite an explicit bound that any exact solution must satisfy. Use it to give a finite test for a fixed input by reconstructing a candidate and checking the original conditions exactly. If this fails, explain which implication or bound is missing.

**Before estimating a remainder**, test whether the same obstruction applies to other allowed classes. Try a simple transformation of the first family. Check boundary cases and overlap, then compare the sizes of the families. State exactly what remains after accounting for them.

**When iterating estimates**, show the interval on which each comparison holds and why the inputs stay there. Track the error through one update, especially when a divisor can approach zero. State the order of limits. If a uniform bound is missing, keep the conclusion conditional.

**For a strict numerical bound**, test the required inequality directly with exact arithmetic or explicit error bounds. Show the signed difference or a comparison that excludes equality. A failed test of the opposite strict inequality still allows equality.

Compare each benchmark in common units. Compute signed differences exactly or bound errors. Before reporting a symbolic difference evaluate both expressions on a small nontrivial admissible input, show the values and resolve any mismatch. Match conclusions to signs and distinguish finite results from limits.

Identify what the experiment can change. Grant that saving with other terms fixed and compare with the target. Remove losses one at a time to see which must improve together. Failure of the estimate leaves the conjecture undecided. For monotone thresholds one separating input can establish order. Bound both before estimating gaps and distinguish restricted baselines from published upper bounds.
