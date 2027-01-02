-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: GPL-3.0-or-later

module
prelude
public import Expected
import Anneal.MirWp
import Anneal.MirSymExec
import Init.Data.BitVec.Bootstrap
import Init.Data.BitVec.Lemmas
import Init.Omega
import Init.SimpLemmas
import Init.Tactics

namespace Proof

open Trusted.MirAst Trusted.MirSemantics
open Anneal.MirWp Anneal.MirTotal Anneal.MirSymExec Spec

/-! ## What the compiled function computes -/

noncomputable def v (id : Nat) : SymScalar := .var id .isize false
noncomputable def both : SymBool :=
  .bin .bitAnd (.cmp .lt (v 0) (v 1)) (.cmp .lt (v 0) (v 2))
noncomputable def vars : List SymVal := [.scalar (v 0), .scalar (v 1), .scalar (v 2)]

theorem run :
    symRunSteps Captured.body_0 80 (symEntry Captured.body_0 vars) = .ret (.bool both) := rfl

/-! ## What that is worth -/

theorem fits (bits : BitVec 128) : checkVal (.scalar (word bits)) (.int .isize false) = true :=
  checkVal_scalar_truncateBits .isize false bits

/-- The three page numbers, by the place of their argument. -/
noncomputable def envOf (a b c : BitVec 128) : SymEnv := fun id =>
  match id with
  | 0 => .scalar (word a)
  | 1 => .scalar (word b)
  | _ => .scalar (word c)

theorem v_eval {env : SymEnv} {id : Nat} {bits : BitVec 128}
    (at_id : env id = .scalar (word bits)) : (v id).eval env = word bits := by
  have e := symScalar_var_eval (env := env) (id := id) (w := .isize) (s := false)
    (by rw [at_id]; exact fits bits)
  rw [at_id] at e
  exact Val.scalar.inj e

theorem and_eval {env : SymEnv} (a b : SymBool) :
    (SymBool.bin .bitAnd a b).eval env = (a.eval env && b.eval env) := by
  rw [SymBool.eval, evalBinOpComp_eq]
  cases a.eval env <;> cases b.eval env <;> rfl

theorem less (a b : BitVec 128) : evalBinOp .lt (.scalar (word a)) (.scalar (word b)) =
    .ok (.bool (decide (decodeScalar (word a) < decodeScalar (word b)))) :=
  (evalBinOp_cmp_eq .isize false _ _).2.2.1

theorem both_eval (a b c : BitVec 128) : both.eval (envOf a b c) =
    (decide (decodeScalar (word a) < decodeScalar (word b)) &&
      decide (decodeScalar (word a) < decodeScalar (word c))) := by
  rw [both, and_eval, SymBool.eval, SymBool.eval, v_eval (env := envOf a b c) (id := 0) rfl,
    v_eval (env := envOf a b c) (id := 1) rfl, v_eval (env := envOf a b c) (id := 2) rfl,
    evalBinOpComp_eq, less, evalBinOpComp_eq, less]

/-! ## The claim -/

theorem all : tells Captured.program := by
  refine ⟨0, ⟨_, rfl, by decide⟩, fun a b c => ⟨both.eval (envOf a b c), ?_, ?_⟩⟩
  · have e : vars.map (SymVal.eval (envOf a b c)) =
        [.scalar (word a), .scalar (word b), .scalar (word c)] := by
      dsimp only [vars, List.map, SymVal.eval]
      rw [v_eval (env := envOf a b c) (id := 0) rfl, v_eval (env := envOf a b c) (id := 1) rfl,
        v_eval (env := envOf a b c) (id := 2) rfl]
    have ok : ValidEntryArgs Captured.body_0 (vars.map (SymVal.eval (envOf a b c))) := by
      rw [e]
      exact checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits a,
        checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits b,
          checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits c, rfl⟩⟩⟩
    have r := (symRunSteps_entry_behavior (p := Captured.program) (defId := 0)
      rfl rfl (envOf a b c) ok run).2.2.1
    rw [e] at r
    exact r
  · rw [both_eval]
    simp only [Bool.and_eq_true, decide_eq_true_eq]

/-! ## No input at all makes it panic or run for ever -/

theorem safe : BodyVerified Captured.program 0 Captured.body_0 (fun _ => True) := by
  refine symRun_bodyVerified rfl rfl (symRunSteps_ret_symRun run) ?_
  intro xs valid _
  obtain ⟨a, _, rfl, ha, r⟩ := checkArgsMatch_cons_iff.mp valid
  obtain ⟨b, _, rfl, hb, r⟩ := checkArgsMatch_cons_iff.mp r
  obtain ⟨c, _, rfl, hc, r⟩ := checkArgsMatch_cons_iff.mp r
  cases checkArgsMatch_nil_iff.mp r
  let env : SymEnv := fun id => match id with | 0 => a | 1 => b | _ => c
  refine ⟨env, ?_⟩
  dsimp only [vars, List.map, SymVal.eval, v]
  rw [symScalar_var_eval (env := env) (id := 0) ha, symScalar_var_eval (env := env) (id := 1) hb,
    symScalar_var_eval (env := env) (id := 2) hc]
  rfl

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, all⟩
  intro id body found
  match id with
  | 0 =>
    have same : Captured.body_0 = body := Option.some.inj found
    subst body
    exact safe
  | _ + 1 => cases found

end Proof
