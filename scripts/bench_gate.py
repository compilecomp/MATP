# CEP:FILE: scripts/bench_gate.py
# CEP:WHAT: Benchmark gate: reads the bench artifacts produced by the current run and enforces per-bench cycle thresholds so CEP-0 cost regressions fail CI (CEP&CC 13.4, 38.48); supports two tiers via --headroom-percent.
# CEP:WHY: CEP&CC Law 4 makes performance a correctness requirement; a gate script keeps the thresholds in one auditable place and deterministic (sorted input, fixed comparisons). Two tiers are required because absolute cycle counts are host-specific: the recording-host tier (default 25 percent) runs on the machine that recorded the baselines, while the shared-runner tier (CI, 400 percent) only bounds catastrophic regressions - GitHub fleet medians for throughput-bound micro-ops swing up to 2.3x across runner models (observed runs 37963490245 vs 37964196220), so a tight absolute gate on shared runners would flake, not detect.
# CEP:CLASS: CEP-2
# CEP:STATUS: complete
# CEP:FAILURE: Exits 1 when an artifact is missing, malformed, or exceeds its threshold; exits 2 on usage errors; exits 0 when all benches pass.
# CEP:ASSUMES: Artifacts live in benches/artifacts/*.json in the documented schema; thresholds are medians in cycles per operation; the fine-grained tier is the pre-push responsibility of the recording host.
# CEP:COST: offline tool; runtime cost irrelevant.
# CEP:EVIDENCE: CI job bench runs this script after cargo bench with --headroom-percent 400; local runs use the default.
# CEP:SECURITY: repository-trusted inputs only; no network; sorted traversal.

import glob
import json
import os
import sys

# CEP:WHAT: Allowed regression headroom over the recorded baseline, in percent.
# CEP:WHY: A named threshold documents how much variance the gate tolerates (CEP&CC 11.3).
CEP_GATE_HEADROOM_PERCENT = 25.0

# CEP:WHAT: Baseline medians (cycles per operation) recorded 2026-10-08 (Phase 1) and 2026-10-10 (Phase 2 additions) on x86-64 (Intel Xeon, virtualized), rustc 1.99.0, release.
# CEP:WHY: The gate compares fresh measurements against these numbers; update them only with a benchmark evidence note (CEP&CC 13.1).
# CEP:NOTE: sat_bcp_step was re-baselined 2026-10-10 from 44.53 to 54.90 cycles: Phase 2 conflict analysis requires per-assignment reason and level recording (SatCore::assign_with_reason adds two stores per propagation), an honest, measured cost of the implication-graph tracking (design 11.1 S18/S19).
# CEP:NOTE: Phase 3 additions recorded 2026-10-14: atp_resolution_step (one full resolution inference: unification, MGU application, conclusion assembly), sat_registry_step (bump_activity over the offset map), atp_passive_step (a passive push/pop pair), atp_selection_flags (compute_selection_flags over a three-literal clause), atp_subsumption_filter and atp_subsumption_verify (the two tiers of one subsumption query), sat_preprocess_round (one full simplify pass over a 32-clause formula), sat_drat_record (one recorder step append).
# CEP:NOTE: atp_resolution_step was re-baselined 2026-10-15 from 241.68 to 105.48 cycles: the Phase 3 review found the fixture's second right-premise literal interned with symbol "p" under the label "q(f(a))" (hash consing made the premise a tautology [not p(f(a)), p(f(a))]); the fixture now interns the intended non-complementary filler s(f(a)), and the honest measurement of the documented premise pair is half the old figure.
CEP_BASELINES = {
    "arena_alloc_bytes": 9.99,
    "clause_new_3lit": 20.36,
    "sat_bcp_step": 54.90,
    "sat_literal_negate": 1.03,
    "substitution_apply_small": 174.53,
    "substitution_lookup": 1.96,
    "term_intern_binary_hit": 37.90,
    "term_symbol_lookup": 2.95,
    "unify_ground_identical": 14.40,
    "unify_bind_pair": 101.88,
    "unify_occurs_reject": 42.35,
    "match_witness_success": 118.27,
    "ordering_kbo_weight": 111.00,
    "ordering_kbo_lex": 238.18,
    "ordering_lpo": 22.22,
    "index_insert": 1496.32,
    "index_retrieve": 1632.91,
    "cdcl_analyze": 697.42,
    "cdcl_decide": 420.41,
    "cdcl_solve_per_conflict": 5372.33,
    # Phase 3 additions (recorded 2026-10-14, same host class as above):
    "atp_resolution_step": 105.48,
    "sat_registry_step": 12.52,
    "atp_passive_step": 5.39,
    "atp_selection_flags": 461.58,
    "atp_subsumption_filter": 9.04,
    # CEP:NOTE: Phase 4 (revised build order) additions recorded 2026-10-20:
    # induction_scheme_install (one scheme clause of a sixteen-clause
    # installation: scan amortized, builder, staging, insert, passive push),
    # induction_scan_node (the same installation amortized per scanned input
    # node), conjecture_enumeration (one window scan plus the T1/T2 templates
    # over a fourteen-unit window), conjecture_filter_discard (one bounded
    # mini refutation on the discarded path - the per-candidate worst case,
    # dominated by the 4096-inference budgeted saturate).
    "induction_scheme_install": 1228.00,
    "induction_scan_node": 614.00,
    "induction_scheme_build": 217.84,
    "conjecture_enumeration": 1217.18,
    "conjecture_filter_discard": 201677.50,
    "atp_subsumption_verify": 136.35,
    "sat_preprocess_round": 1235076.13,
    "sat_drat_record": 1.19,
    # Phase 4 additions (recorded 2026-10-16, same host class as above):
    "avatar_split_step": 780.71,
    "avatar_intern_step": 76.99,
    "deque_push_pop": 31.44,
    "deque_steal": 68.65,
    "mpmc_enqueue_dequeue": 1008.83,
    "codec_roundtrip": 2281.13,
    # CEP:NOTE: Phase 5 additions (revised build order) recorded 2026-11-19,
    # same host class as above: theory_congruence_check (one closure check:
    # reset, four asserted merges, the signature fixpoint over a twelve-node
    # two-layer term graph), theory_dl_check (one difference-logic check:
    # reset, thirty-two asserted constraints including two zero-equality
    # pairs, one Bellman-Ford), theory_dpll_t_solve / theory_dpll_t_unsat
    # (one full DPLL(T) run over a fresh 12 MiB fixture: solver construction,
    # atom registration, clause encoding, and the SAT or UNSAT end -
    # allocation-dominated by the fresh-fixture discipline shared with the
    # preprocessing round bench).
    "theory_congruence_check": 1235.996,
    "theory_dl_check": 4904.604,
    "theory_dpll_t_solve": 7746111.5,
    "theory_dpll_t_unsat": 7789092.5,
    # CEP:NOTE: Phase 6 additions (revised build order) recorded 2026-11-30,
    # same host class as above: math_rational_mul (one exact rational
    # multiplication with its gcd normalization), math_poly_normalize (one
    # ring normalization of a seven-atom duplicate-monomial presentation:
    # validation, the accumulation map with cancellation, the canonical
    # sort), math_fm_check (one full Fourier-Motzkin decision over the
    # minimal refuting two-variable system: one elimination round, the
    # contradiction row, the certificate extraction, and the
    # self-verification), math_farkas_check (one certificate verification
    # over a four-atom system - the trust decision per refutation).
    "math_rational_mul": 54.14,
    "math_poly_normalize": 1831.35,
    "math_fm_check": 2706.63,
    "math_farkas_check": 584.21,
    # CEP:NOTE: Phase 6b (CEP-1071) additions recorded 2026-11-30:
    # math_simplex_solve (one full simplex decide() over the strict
    # fragment's minimal refuting system: the relaxed phase, the strict
    # phase's auxiliary LP, and the certificate self-verification) and
    # math_bnb_solve (one full branch-and-bound tree walk over the integer
    # infeasibility of x + y = 3/2 on the non-negative integers: two branch
    # nodes, both leaves simplex-refuted).
    "math_simplex_solve": 6476.57,
    "math_bnb_solve": 6670.39,
    # CEP:NOTE: Phase 6c (CEP-1073 narrowed) addition recorded 2026-12-01:
    # math_groebner_solve (one full Groebner solve over the membership case
    # 5xy + y - x - 5 against the generators xy - 1 and x^2 - 1: phase A's
    # two inter-reductions, the six-pair Buchberger loop with the two
    # additions y - x and 1 - y^2, the target reduction to zero, the
    # cofactor conversion, and the expansion self-check). Re-baselined
    # 2026-12-01 from 109395.14 to the measured 181201.85: the S-pair
    # criterion self-check (CEP-1073 narrowed again) now verifies the
    # delivered basis's Groebner property in-engine before any outcome
    # leaves - six more S-polynomial reductions on this fixture, an honest,
    # measured cost of the soundness guarantee.
    "math_groebner_solve": 181201.85,
    # CEP:NOTE: Phase 6d (CEP-1073 narrowed again) addition recorded
    # 2026-12-01: math_f4_solve (the SAME membership case through the F4
    # batch engine: phase A's two inter-reductions, the block loop's five
    # matrices with their echelon reductions and provenance tracking, the
    # target reduction, and the expansion self-check). At this fixture's
    # toy scale (4x4 matrices) the batch machinery costs ~1.6x the
    # Buchberger engine - the measured fact the reduction-matrix
    # discipline exists to surface; F4's advantage is expected on dense
    # large-degree systems, not here.
    "math_f4_solve": 292309.98,

    # CEP:NOTE: Phase 6e (CEP-1073 narrowed three times) addition recorded
    # 2026-12-01: math_cooper_solve (one quantified variable eliminated over
    # the four-candidate Ferrante-Rackoff set - x0 <= x1 + 1 and 0 <= x0 with
    # x0 existential - each substituted system decided by the simplex core).
    # At ~9.2K cycles/op the QE surface is ~20x cheaper than the Groebner
    # engines on their fixture: one round of four tiny simplex decisions is
    # the whole run.
    "math_cooper_solve": 9180.28,
}


# CEP:WHAT: Loads one artifact and returns its name and median.
# CEP:WHY: Single parse point with schema validation.
# CEP:STATUS: complete
# CEP:FAILURE: returns None on missing keys or bad numbers.
# CEP:ASSUMES: the documented schema.
# CEP:COST: constant.
# CEP:EVIDENCE: gate checks.
# CEP:SECURITY: none.
def load_artifact(path):
    with open(path) as handle:
        data = json.load(handle)
    if "name" not in data or "cycles_median" not in data:
        return None
    return data["name"], float(data["cycles_median"])


# CEP:WHAT: Entry point: gate every baseline against the artifacts at the given headroom tier.
# CEP:WHY: See file header.
# CEP:STATUS: complete
# CEP:FAILURE: exit 1 on any miss or regression, exit 2 on a usage error.
# CEP:ASSUMES: run from the repository root.
# CEP:COST: O(artifacts).
# CEP:EVIDENCE: CI bench job; local pre-push runs.
# CEP:SECURITY: none.
def main():
    headroom = CEP_GATE_HEADROOM_PERCENT
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == "--headroom-percent":
        try:
            headroom = float(args[1])
        except ValueError:
            print("usage: bench_gate.py [--headroom-percent N]")
            return 2
        if headroom <= 0:
            print("headroom must be positive")
            return 2
    elif args:
        print("usage: bench_gate.py [--headroom-percent N]")
        return 2
    print("bench gate tier: +{:.0f}% headroom".format(headroom))
    artifacts = {}
    for path in sorted(glob.glob(os.path.join("benches", "artifacts", "*.json"))):
        loaded = load_artifact(path)
        if loaded is not None:
            artifacts[loaded[0]] = loaded[1]
    failures = []
    for name, baseline in sorted(CEP_BASELINES.items()):
        if name not in artifacts:
            failures.append("missing artifact for {}".format(name))
            continue
        limit = baseline * (1.0 + headroom / 100.0)
        measured = artifacts[name]
        if measured > limit:
            failures.append(
                "{}: {:.2f} cycles exceeds gate {:.2f} (baseline {:.2f} + {:.0f}%)".format(
                    name, measured, limit, baseline, headroom
                )
            )
        else:
            print("PASS {} {:.2f} <= {:.2f}".format(name, measured, limit))
    if failures:
        for failure in failures:
            print("FAIL {}".format(failure))
        return 1
    print("bench gate: all benches within thresholds")
    return 0


if __name__ == "__main__":
    sys.exit(main())
